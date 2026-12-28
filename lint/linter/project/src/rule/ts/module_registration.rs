use std::path::Path;

use oxc_ast::ast::Argument;
use oxc_ast::ast::Expression;
use oxc_ast::ast::ImportDeclaration;
use oxc_ast::ast::ImportDeclarationSpecifier;
use oxc_ast::ast::Statement;
use oxc_span::GetSpan as _;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::case::Case;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::lint::rule::Rule;

use crate::file::ts::TsFileExt as _;
use crate::file::ts::ext::CallExpressionExt as _;

pub const RULE: Rule = Rule {
    id: "module-registration",
    reason: Some("`this.appModules` and `moduleState` find only a module that `module/index.ts` registers. When the file has only registrations, an absent one is easy to see."),
};

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    if path != Path::new("src/module/index.ts") {
        return Vec::new();
    }

    let mut diagnostics = Vec::new();
    let statements = &file.semantic.nodes().program().body;
    if !file.named_imports("ian-framework-fe").any(|(imported, _)| imported == "registerModule") {
        let problem = "`module/index.ts` does not import `registerModule` from `ian-framework-fe`.";
        let fix = "Add `import {registerModule} from \"ian-framework-fe\";`.";
        diagnostics.push(Diagnostic::ian_lint(path, 1, 1, RULE, problem, fix));
    }
    if !statements.iter().any(|statement| is_module_map(file, statement)) {
        let problem = "`module/index.ts` does not declare the interface `ModuleMap` of `ian-framework-fe`.";
        let fix = "Add `declare module \"ian-framework-fe\"` with only `interface ModuleMap`, and give the interface one member for each module.";
        diagnostics.push(Diagnostic::ian_lint(path, 1, 1, RULE, problem, fix));
    }

    for statement in statements {
        let Statement::ImportDeclaration(import) = statement else {
            if !is_module_map(file, statement) && register_arguments(statement).is_none() {
                let (line, column) = file.position(statement.span().start);
                let problem = "`module/index.ts` has code that does not register a module.";
                let fix = "Keep only the imports, the `ModuleMap` declaration, and the `registerModule` calls. Move the other code to a module or to `util/`.";
                diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
            }
            continue;
        };

        let import_path = file.string(&import.source);
        let imported = only_imported_name(import);
        if import_path == "ian-framework-fe" && imported == Some("registerModule") {
            continue;
        }
        let (line, column) = file.position(import.span.start);
        // `user-setting` and `UserSettingModule` of `./user-setting`.
        let module = import_path
            .strip_prefix("./")
            .filter(|folder| !folder.contains('/'))
            .map(|folder| (folder, format!("{}Module", Case::Pascal.convert(folder))))
            .filter(|(_, class)| imported == Some(class.as_str()));
        let Some((folder, class)) = module else {
            let problem = format!("The import from `{import_path}` is not only `registerModule` or only the class of a module.");
            let fix = "Import only `registerModule` from `ian-framework-fe`, and only the module class from `./` and the name of the module folder. Do not use an alias or `type`.";
            diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
            continue;
        };

        let key = Case::Camel.convert(folder);
        if !statements.iter().any(|other| is_registration(file, other, &key, &class)) {
            let problem = format!("`module/index.ts` imports `{class}`, but does not register it as `{key}`.");
            let fix = format!("Add `registerModule(\"{key}\", new {class}());`.");
            diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
        }
    }
    diagnostics
}

/// `x` of `import {x} from "..."`. `None` for an import with more names, with an alias, or with `type`.
fn only_imported_name(import: &ImportDeclaration<'static>) -> Option<&'static str> {
    let [ImportDeclarationSpecifier::ImportSpecifier(specifier)] = import.specifiers.as_ref()?.as_slice() else {
        return None;
    };
    let name = specifier.local.name.as_str();
    let is_value = import.import_kind.is_value() && specifier.import_kind.is_value();
    (is_value && specifier.imported.name() == name).then_some(name)
}

/// The arguments of `registerModule(...);`. `None` for a different statement.
fn register_arguments<'a>(statement: &'a Statement<'static>) -> Option<&'a [Argument<'static>]> {
    let Statement::ExpressionStatement(statement) = statement else { return None };
    let Expression::CallExpression(call) = &statement.expression else { return None };
    (call.plain_callee() == Some("registerModule")).then_some(call.arguments.as_slice())
}

/// `registerModule("{key}", new {class}());`.
fn is_registration(file: &TsFile, statement: &Statement<'static>, key: &str, class: &str) -> bool {
    let Some([Argument::StringLiteral(name), Argument::NewExpression(instance)]) = register_arguments(statement) else {
        return false;
    };
    let Expression::Identifier(created) = &instance.callee else { return false };
    file.string(name) == key && created.name == class && instance.arguments.is_empty()
}

/// `declare module "ian-framework-fe"` with only the interface `ModuleMap`.
fn is_module_map(file: &TsFile, statement: &Statement<'static>) -> bool {
    let Statement::TSExternalModuleDeclaration(module) = statement else { return false };
    let Some(body) = &module.body else { return false };
    let [Statement::TSInterfaceDeclaration(interface)] = body.body.as_slice() else { return false };
    module.declare && file.string(&module.id) == "ian-framework-fe" && interface.id.name == "ModuleMap"
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use ian_lint_core::file::ts::TsFile;

    use super::is_module_map;
    use super::is_registration;
    use super::only_imported_name;

    #[test]
    fn only_imported_name_is_of_one_value_with_no_alias() {
        let source = "\
import {A} from \"a\";
import {A, B} from \"a\";
import {A as B} from \"a\";
import {type A} from \"a\";
import type {A} from \"a\";
import A from \"a\";
import \"a\";
";
        let file = TsFile::parse(Path::new("a.ts"), source).unwrap();
        let names: Vec<_> = file.imports().map(|(import, _)| only_imported_name(import)).collect();
        assert_eq!(names, [Some("A"), None, None, None, None, None, None]);
    }

    #[test]
    fn is_registration_reads_the_key_and_the_class() {
        let source = "\
registerModule(\"a\", new AModule());
registerModule(\"b\", new AModule());
registerModule(\"a\", new BModule());
registerModule(\"a\", new AModule(1));
register(\"a\", new AModule());
";
        let file = TsFile::parse(Path::new("a.ts"), source).unwrap();
        let body = &file.semantic.nodes().program().body;
        assert_eq!(
            body.iter().map(|statement| is_registration(&file, statement, "a", "AModule")).collect::<Vec<_>>(),
            [true, false, false, false, false]
        );
    }

    #[test]
    fn is_module_map_is_a_declaration_with_only_the_interface() {
        let source = "\
declare module \"ian-framework-fe\" { interface ModuleMap {} }
declare module \"other\" { interface ModuleMap {} }
declare module \"ian-framework-fe\" { interface Other {} }
declare module \"ian-framework-fe\" { interface ModuleMap {} interface Other {} }
";
        let file = TsFile::parse(Path::new("a.ts"), source).unwrap();
        let body = &file.semantic.nodes().program().body;
        assert_eq!(body.iter().map(|statement| is_module_map(&file, statement)).collect::<Vec<_>>(), [true, false, false, false]);
    }
}
