use std::path::Path;

use oxc_ast::ast::Declaration;
use oxc_ast::ast::Statement;
use oxc_span::GetSpan as _;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::case::Case;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::lint::rule::Rule;

use crate::file::path::FePathExt as _;
use crate::file::ts::TsFileExt as _;
use crate::file::ts::ext::ClassExt as _;

pub const RULE: Rule = Rule {
    id: "module-definition",
    reason: Some(
        "A reader finds the store and the actions of each module in the same place. The file has the class and no instance, so other code gets the module only through `this.appModules` or `moduleState`.",
    ),
};

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    let Some(folder) = path.module_of_index() else { return Vec::new() };
    let module = Case::Pascal.convert(folder);
    let class_name = format!("{module}Module");

    let mut diagnostics = Vec::new();
    let imports_module = file.named_imports("ian-framework-fe").any(|(imported, local)| imported == "Module" && local == "Module");
    if !imports_module {
        let problem = "The module does not import `Module` from `ian-framework-fe`.";
        let fix = "Import `Module` from `ian-framework-fe`, with no alias.";
        diagnostics.push(Diagnostic::ian_lint(path, 1, 1, RULE, problem, fix));
    }

    let has_module_class = file.declarations().any(|(is_exported, declaration)| is_exported && is_module_class(declaration, &class_name));
    if !has_module_class {
        let key = Case::Camel.convert(folder);
        let problem = format!("The module has no exported class `{class_name}` that extends `Module`.");
        let fix = format!("Write the module as `export class {class_name} extends Module<{module}Store, \"{key}\">`.");
        diagnostics.push(Diagnostic::ian_lint(path, 1, 1, RULE, problem, fix));
    }

    for statement in &file.semantic.nodes().program().body {
        if matches!(statement, Statement::ImportDeclaration(_)) {
            continue;
        }
        let (is_exported, declaration) = if let Statement::ExportDeclaration(export) = statement {
            (true, Some(&export.declaration))
        } else {
            (false, statement.as_declaration())
        };
        // Without the module class, each class is permitted here, because the error above is about that class.
        let is_permitted = declaration.is_some_and(|declaration| {
            let is_class = matches!(declaration, Declaration::ClassDeclaration(_));
            (is_class && !has_module_class) || (is_exported && is_module_class(declaration, &class_name))
        });
        if is_permitted {
            continue;
        }

        let (line, column) = file.position(statement.span().start);
        if let Some(name) = declaration.and_then(type_name) {
            let problem = format!("The type `{name}` is in the `index.ts` of a module.");
            let fix = "Move the type to `type.ts`.";
            diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
        } else {
            let problem = "The `index.ts` of a module has code that is not the module class.";
            let fix = "Move the code into the module class, or to a different file of the module.";
            diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
        }
    }
    diagnostics
}

/// `class {class_name} extends Module`.
fn is_module_class(declaration: &Declaration<'static>, class_name: &str) -> bool {
    let Declaration::ClassDeclaration(class) = declaration else { return false };
    let has_name = class.id.as_ref().is_some_and(|id| id.name == class_name);
    has_name && class.base_name() == Some("Module")
}

/// The name of a type alias or an interface.
fn type_name(declaration: &Declaration<'static>) -> Option<&'static str> {
    if let Declaration::TSTypeAliasDeclaration(alias) = declaration {
        return Some(alias.id.name.as_str());
    }
    let Declaration::TSInterfaceDeclaration(interface) = declaration else { return None };
    Some(interface.id.name.as_str())
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use ian_lint_core::file::ts::TsFile;

    use super::is_module_class;
    use super::type_name;

    #[test]
    fn is_module_class_reads_the_name_and_the_base_class() {
        let file = TsFile::parse(
            Path::new("a.ts"),
            "class A extends Module<S, \"a\"> {}\nclass B extends Module<S, \"a\"> {}\nclass A extends Other {}\nclass A {}",
        )
        .unwrap();
        assert_eq!(file.declarations().map(|(_, item)| is_module_class(item, "A")).collect::<Vec<_>>(), [true, false, false, false]);
    }

    #[test]
    fn type_name_is_of_a_type_alias_and_an_interface() {
        let file = TsFile::parse(Path::new("a.ts"), "type A = 1;\ninterface B {}\nclass C {}").unwrap();
        assert_eq!(file.declarations().map(|(_, item)| type_name(item)).collect::<Vec<_>>(), [Some("A"), Some("B"), None]);
    }
}
