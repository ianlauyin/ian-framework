use std::path::Path;

use oxc_ast::ast::Argument;
use oxc_ast::ast::Expression;
use oxc_ast::ast::ImportDeclaration;
use oxc_ast::ast::ImportDeclarationSpecifier;
use oxc_ast::ast::Statement;
use oxc_span::GetSpan as _;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "module-registration",
    reason: Some("Module registration has one shape, so each module is in `ModuleMap` and has one instance."),
};

const BASE: &str = "Module";
const REGISTER: &str = "registerModule";
const MODULE_MAP: &str = "ModuleMap";
const PACKAGE: &str = "ian-framework-fe";

/// The import of a module class.
struct ModuleImport {
    class: String,
    key: String,
    line: u32,
    column: u32,
}

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    if path != Path::new("src/module/index.ts") {
        return Vec::new();
    }
    let statements = &file.semantic.nodes().program().body;
    let mut diagnostics = Vec::new();
    let mut has_register_import = false;
    let mut has_module_map = false;
    let mut modules = Vec::new();
    for statement in statements {
        let (line, column) = file.position(statement.span().start);
        if let Statement::ImportDeclaration(import) = statement {
            let from = file.string(&import.source);
            has_register_import |= from == PACKAGE && imports_name(import, REGISTER);
            let single = single_import(import);
            if from == PACKAGE && single == Some(REGISTER) {
                continue;
            }
            let class = module_folder(from).map(|folder| (format!("{}{BASE}", pascal_case(folder)), camel_case(folder)));
            if let Some((class, key)) = class.filter(|(class, _)| single == Some(class.as_str())) {
                modules.push(ModuleImport { class, key, line, column });
            } else {
                let problem = format!("The module index import `{from}` is not `{REGISTER}` or a module class.");
                let fix = format!("Import only `{REGISTER}` from `{PACKAGE}` and one module class from each module folder.");
                diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
            }
        } else if is_module_map(file, statement) {
            has_module_map = true;
        } else if register_arguments(statement).is_none() {
            let problem = "`module/index.ts` has code outside the module registration shape.";
            let fix = format!("Keep only module imports, the `{MODULE_MAP}` declaration, and the `{REGISTER}` calls.");
            diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
        }
    }
    if !has_register_import {
        let problem = format!("The module index does not import `{REGISTER}` from `{PACKAGE}`.");
        let fix = format!("Import `{REGISTER}` from `{PACKAGE}`.");
        diagnostics.push(Diagnostic::ian_lint(path, 1, 1, RULE, problem, fix));
    }
    if !has_module_map {
        let problem = format!("The module index does not declare `{MODULE_MAP}` in `{PACKAGE}`.");
        let fix = format!("Declare module `{PACKAGE}` with interface `{MODULE_MAP}`.");
        diagnostics.push(Diagnostic::ian_lint(path, 1, 1, RULE, problem, fix));
    }
    for module in modules {
        if !statements.iter().any(|statement| is_module_registration(file, statement, &module)) {
            let problem = format!("The module index does not register `{}`.", module.class);
            let fix = format!("Call `{REGISTER}(\"{}\", new {}());`.", module.key, module.class);
            diagnostics.push(Diagnostic::ian_lint(path, module.line, module.column, RULE, problem, fix));
        }
    }
    diagnostics
}

/// The import has `{name}` or `{name as x}`.
fn imports_name(import: &ImportDeclaration<'static>, name: &str) -> bool {
    let mut specifiers = import.specifiers.iter().flatten();
    specifiers.any(|specifier| matches!(specifier, ImportDeclarationSpecifier::ImportSpecifier(specifier) if specifier.imported.name() == name))
}

/// The name, when the import is only one `{x}` with no alias and no `type`.
fn single_import(import: &ImportDeclaration<'static>) -> Option<&'static str> {
    let [ImportDeclarationSpecifier::ImportSpecifier(specifier)] = import.specifiers.as_ref()?.as_slice() else {
        return None;
    };
    let name = specifier.local.name.as_str();
    (import.import_kind.is_value() && specifier.import_kind.is_value() && specifier.imported.name() == name).then_some(name)
}

fn module_folder(from: &str) -> Option<&str> {
    let name = from.strip_prefix("./").or_else(|| from.strip_prefix("module/"))?;
    (!name.is_empty() && !name.contains('/')).then_some(name)
}

/// The arguments of the call, when the statement is `registerModule(...);`.
fn register_arguments<'a>(statement: &'a Statement<'static>) -> Option<&'a [Argument<'static>]> {
    let Statement::ExpressionStatement(statement) = statement else { return None };
    let Expression::CallExpression(call) = &statement.expression else { return None };
    matches!(&call.callee, Expression::Identifier(callee) if callee.name == REGISTER).then_some(call.arguments.as_slice())
}

/// `registerModule("{key}", new {Class}());`.
fn is_module_registration(file: &TsFile, statement: &Statement<'static>, module: &ModuleImport) -> bool {
    let Some([Argument::StringLiteral(key), Argument::NewExpression(new)]) = register_arguments(statement) else {
        return false;
    };
    file.string(key) == module.key && matches!(&new.callee, Expression::Identifier(class) if class.name == module.class.as_str()) && new.arguments.is_empty()
}

/// `declare module "ian-framework-fe"` with only the interface `ModuleMap`.
fn is_module_map(file: &TsFile, statement: &Statement<'static>) -> bool {
    let Statement::TSExternalModuleDeclaration(module) = statement else { return false };
    let Some([Statement::TSInterfaceDeclaration(interface)]) = module.body.as_ref().map(|block| block.body.as_slice()) else {
        return false;
    };
    module.declare && file.string(&module.id) == PACKAGE && interface.id.name == MODULE_MAP
}

fn pascal_case(name: &str) -> String {
    let mut out = String::new();
    for word in name.split(['-', '_']) {
        let mut chars = word.chars();
        let Some(first) = chars.next() else { continue };
        out.extend(first.to_uppercase());
        out.push_str(chars.as_str());
    }
    out
}

fn camel_case(name: &str) -> String {
    let pascal = pascal_case(name);
    let mut chars = pascal.chars();
    let Some(first) = chars.next() else { return pascal };
    first.to_lowercase().chain(chars).collect()
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use ian_lint_core::diagnostic::Diagnostic;

    use super::diagnose;

    use crate::ts::tests::with_source;

    fn diagnostics(path: &str, source: &str) -> Vec<Diagnostic> {
        with_source(Path::new(path), source, diagnose)
    }

    const SOURCE: &str = "\
import {registerModule} from \"ian-framework-fe\";
import {UserSettingModule} from \"./user-setting\";

declare module \"ian-framework-fe\" {
    interface ModuleMap {
        userSetting: UserSettingModule;
    }
}

registerModule(\"userSetting\", new UserSettingModule());
";

    #[test]
    fn a_module_index_with_the_registration_shape_passes() {
        assert!(diagnostics("src/module/index.ts", SOURCE).is_empty());
    }

    #[test]
    fn a_file_that_is_not_the_module_index_passes() {
        for path in ["src/module/user-setting/index.ts", "src/util/index.ts"] {
            assert!(diagnostics(path, "const other = 1;\n").is_empty());
        }
    }

    #[test]
    fn a_module_index_with_an_alias_module_import_passes() {
        let source = SOURCE.replace("./user-setting", "module/user-setting");
        assert!(diagnostics("src/module/index.ts", &source).is_empty());
    }

    #[test]
    fn a_module_index_with_a_bad_import_fails() {
        for line in [
            "import {UserSettingModule} from \"./types\";",
            "import type {UserSettingModule} from \"./user-setting\";",
            "import {UserSettingModule as Module} from \"./user-setting\";",
            "import {Module} from \"ian-framework-fe\";",
        ] {
            let source = SOURCE.replace("import {UserSettingModule} from \"./user-setting\";", line);
            let found = diagnostics("src/module/index.ts", &source);
            assert!(
                found
                    .iter()
                    .any(|item| item.problem == format!("The module index import `{}` is not `registerModule` or a module class.", import_source(line)))
            );
            assert_eq!(found[0].rule.id, "module-registration");
        }
    }

    #[test]
    fn a_module_index_without_the_register_import_or_module_map_fails() {
        let source = SOURCE.replace("import {registerModule} from \"ian-framework-fe\";\n", "").replace(
            "declare module \"ian-framework-fe\" {\n    interface ModuleMap {\n        userSetting: UserSettingModule;\n    }\n}\n\n",
            "",
        );
        let found = diagnostics("src/module/index.ts", &source);
        let problems: Vec<_> = found.iter().map(|item| item.problem.as_str()).collect();
        assert_eq!(
            problems,
            [
                "The module index does not import `registerModule` from `ian-framework-fe`.",
                "The module index does not declare `ModuleMap` in `ian-framework-fe`.",
            ]
        );
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Import `registerModule` from `ian-framework-fe`.");
        assert_eq!(found[1].fix.as_deref().unwrap_or_default(), "Declare module `ian-framework-fe` with interface `ModuleMap`.");
    }

    #[test]
    fn a_module_index_without_a_registration_fails() {
        let source = SOURCE.replace("registerModule(\"userSetting\", new UserSettingModule());\n", "");
        let found = diagnostics("src/module/index.ts", &source);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].line, 2);
        assert_eq!(found[0].problem, "The module index does not register `UserSettingModule`.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Call `registerModule(\"userSetting\", new UserSettingModule());`.");
    }

    #[test]
    fn a_module_index_with_a_wrong_registration_fails() {
        for line in [
            "registerModule(\"settings\", new UserSettingModule());",
            "registerModule(\"userSetting\", new OtherModule());",
            "registerModule(\"userSetting\", new UserSettingModule(1));",
            "registerModule(\"userSetting\");",
        ] {
            let source = SOURCE.replace("registerModule(\"userSetting\", new UserSettingModule());", line);
            let found = diagnostics("src/module/index.ts", &source);
            assert!(found.iter().any(|item| item.problem == "The module index does not register `UserSettingModule`."));
        }
    }

    #[test]
    fn other_code_in_a_module_index_fails() {
        for line in ["const helper = 1;", "export const other = 1;", "interface Local {}"] {
            let source = format!("{SOURCE}\n{line}\n");
            let found = diagnostics("src/module/index.ts", &source);
            assert_eq!(found.len(), 1);
            assert_eq!(found[0].problem, "`module/index.ts` has code outside the module registration shape.");
            assert_eq!(
                found[0].fix.as_deref().unwrap_or_default(),
                "Keep only module imports, the `ModuleMap` declaration, and the `registerModule` calls."
            );
        }
    }

    fn import_source(line: &str) -> &str {
        line.rsplit_once("from \"").and_then(|(_, rest)| rest.strip_suffix("\";")).unwrap_or("")
    }
}
