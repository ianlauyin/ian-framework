use std::path::Path;

use oxc_ast::ast::Argument;
use oxc_ast::ast::Class;
use oxc_ast::ast::Declaration;
use oxc_ast::ast::Expression;
use oxc_ast::ast::Statement;
use oxc_span::GetSpan as _;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::case::Case;
use ian_lint_core::file::path::PathExt as _;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::file::ts::constant::Const;
use ian_lint_core::lint::rule::Rule;

use crate::file::path::FePathExt as _;
use crate::file::ts::TsFileExt as _;
use crate::file::ts::ext::CallExpressionExt as _;
use crate::file::ts::ext::ClassExt as _;

pub const RULE: Rule = Rule {
    id: "page-context",
    reason: Some("The class and the export of a page have the name of its folder, so a reader finds the page from a use of its export. The file has only the page, so all its code has one owner."),
};

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    let Some(page) = page_of_context(path) else { return Vec::new() };
    let class_name = format!("{}Page", Case::Pascal.convert(page));

    let mut diagnostics = Vec::new();
    let imports_page_context = file.named_imports("ian-framework-fe").any(|(imported, local)| imported == "PageContext" && local == "PageContext");
    if !imports_page_context {
        let problem = "The page context does not import `PageContext` from `ian-framework-fe`.";
        let fix = "Import `PageContext` from `ian-framework-fe`, with no alias.";
        diagnostics.push(Diagnostic::ian_lint(path, 1, 1, RULE, problem, fix));
    }

    let class = file.declarations().find_map(|(exported, declaration)| {
        let Declaration::ClassDeclaration(class) = declaration else { return None };
        (class.base_name() == Some("PageContext")).then_some((exported, &**class))
    });
    if let Some((exported, class)) = class {
        if exported {
            let (line, column) = file.position(class.span.start);
            let problem = "The class of the page context has an export.";
            let fix = format!("Remove `export` from the class. Use `{}Page` in other files.", Case::Camel.convert(page));
            diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
        }
        diagnostics.extend(diagnose_names(path, file, page, &class_name, class));
        diagnostics.extend(diagnose_other_code(path, file, page, class));
    } else {
        let problem = "The page context has no class that extends `PageContext`.";
        let fix = format!("Write the page context as `class {class_name} extends PageContext<{class_name}Store>`.");
        diagnostics.push(Diagnostic::ian_lint(path, 1, 1, RULE, problem, fix));
    }

    diagnostics
}

/// `login` for `src/page/login/context.ts`, and `main` for `src/page/context.ts`, the context of the root page.
/// `None` for a `context.ts` in a folder that is not a page, such as `Main`.
fn page_of_context(path: &Path) -> Option<&str> {
    if !path.ends_with("context.ts") {
        return None;
    }
    let page = path.page().filter(|page| path.parent() == Some(page))?;
    Some(page.strip_prefix("src/page").ok()?.name().unwrap_or("main"))
}

/// The value of `constant` is `registerPage(new {class_name}())`.
fn is_registration(file: &TsFile, constant: &Const, class_name: &str) -> bool {
    let Expression::CallExpression(call) = constant.value else { return false };
    let [Argument::NewExpression(instance)] = call.arguments.as_slice() else { return false };
    let Expression::Identifier(created) = &instance.callee else { return false };
    // The page `register` imports `registerPage` with an alias, because its export has that name.
    let import = file.named_imports("ian-framework-fe").find(|(imported, _)| *imported == "registerPage");
    let register_page = import.map_or("registerPage", |(_, local)| local);
    call.plain_callee() == Some(register_page) && created.name == class_name
}

/// The class and the export of the page have the name of the page folder.
fn diagnose_names(path: &Path, file: &TsFile, page: &str, class_name: &str, class: &Class<'static>) -> Vec<Diagnostic> {
    let export_name = format!("{}Page", Case::Camel.convert(page));
    let (line, column) = file.position(class.span.start);

    let mut diagnostics = Vec::new();
    if !class.id.as_ref().is_some_and(|id| id.name == class_name) {
        let problem = format!("The class of the page context does not have the name `{class_name}`.");
        let fix = format!("Name the class `{class_name}`.");
        diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
    }

    let is_registered = file
        .consts()
        .any(|constant| constant.exported && constant.id.name == export_name.as_str() && is_registration(file, &constant, class_name));
    if !is_registered {
        let problem = format!("The page context does not export `{export_name}` as `registerPage(new {class_name}())`.");
        let fix = format!("Add `export const {export_name} = registerPage(new {class_name}());`.");
        diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
    }
    diagnostics
}

/// The file has only the imports, the page class, and its registration.
fn diagnose_other_code(path: &Path, file: &TsFile, page: &str, class: &Class<'static>) -> Vec<Diagnostic> {
    let export_name = format!("{}Page", Case::Camel.convert(page));
    let class_name = class.id.as_ref().map_or("", |id| id.name.as_str());
    // `diagnose_names` gives the error of a registration with an incorrect name or value.
    let registration = file
        .consts()
        .find(|constant| constant.id.name == export_name.as_str() || is_registration(file, constant, class_name))
        .map(|constant| constant.declarator.span);

    let is_page = |statement: &Statement<'static>| {
        let span = statement.span();
        matches!(statement, Statement::ImportDeclaration(_)) || span.contains_inclusive(class.body.span) || registration.is_some_and(|registration| span.contains_inclusive(registration))
    };
    let statements = file.semantic.nodes().program().body.iter();
    statements
        .filter(|statement| !is_page(statement))
        .map(|statement| {
            let (line, column) = file.position(statement.span().start);
            let problem = "The page context has code that is not the page class or its registration.";
            let fix = "Move the code to a field of the class, or to `util` next to `context.ts`.";
            Diagnostic::ian_lint(path, line, column, RULE, problem, fix)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use ian_lint_core::file::ts::TsFile;

    use super::is_registration;
    use super::page_of_context;

    #[test]
    fn page_of_context_is_the_name_of_the_page_folder() {
        let pages = [
            "src/page/login/context.ts",
            "src/page/user/home/context.ts",
            "src/page/context.ts",
            "src/page/login/Main/context.ts",
            "src/page/login/index.ts",
            "src/util/context.ts",
        ];
        assert_eq!(pages.map(|path| page_of_context(Path::new(path))), [Some("login"), Some("home"), Some("main"), None, None, None]);
    }

    #[test]
    fn is_registration_reads_the_function_and_the_class() {
        let is_registered = |source: &str| {
            let file = TsFile::parse(Path::new("a.ts"), source).unwrap();
            is_registration(&file, &file.consts().next().unwrap(), "A")
        };
        assert!(is_registered("const a = registerPage(new A());"));
        assert!(is_registered("import {registerPage as register} from \"ian-framework-fe\";\nconst a = register(new A());"));
        assert!(!is_registered("const a = registerPage(new B());"));
        assert!(!is_registered("const a = register(new A());"));
        assert!(!is_registered("const a = new A();"));
    }
}
