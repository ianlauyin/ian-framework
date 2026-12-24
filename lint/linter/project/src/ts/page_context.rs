use std::ffi::OsStr;
use std::path::Path;

use oxc_ast::ast::Argument;
use oxc_ast::ast::Class;
use oxc_ast::ast::ClassElement;
use oxc_ast::ast::Declaration;
use oxc_ast::ast::Expression;
use oxc_ast::ast::ImportDeclarationSpecifier;
use oxc_ast::ast::Statement;
use oxc_ast::ast::TSType;
use oxc_ast::ast::TSTypeName;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::case::Case;
use ian_lint_core::file::ts::Const;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "page-context",
    reason: Some("Each page context has the same shape, and the store type of a page is in one file."),
};

const BASE: &str = "PageContext";
const PACKAGE: &str = "ian-framework-fe";
const INITIAL: &str = "initialState";
const TYPES: &str = "./type";
const REGISTER: &str = "registerPage";
/// The name of the root page: `context.ts` directly in `page`.
const ROOT_PAGE: &str = "main";

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    let parts: Vec<_> = path.iter().filter_map(OsStr::to_str).collect();
    let ["src", "page", pages @ .., "context.ts"] = &*parts else { return Vec::new() };
    // A page is a folder with a name that starts with a lowercase letter, with only pages between it and `page`.
    if !pages.iter().all(|name| name.starts_with(|first: char| first.is_ascii_lowercase())) {
        return Vec::new();
    }
    let page = pages.last().copied().unwrap_or(ROOT_PAGE);
    let mut diagnostics = Vec::new();
    if !imports(file, PACKAGE).any(|(imported, local)| imported == BASE && local == BASE) {
        let problem = format!("The page context does not import `{BASE}` from `{PACKAGE}`.");
        let fix = format!("Import `{BASE}` from `{PACKAGE}`.");
        diagnostics.push(Diagnostic::ian_lint(path, 1, 1, RULE, problem, fix));
    }
    // The exported class, with the start of its `export`.
    let class = file.semantic.nodes().program().body.iter().find_map(|statement| {
        let Statement::ExportDeclaration(export) = statement else { return None };
        let Declaration::ClassDeclaration(class) = &export.declaration else { return None };
        (base_name(class) == Some(BASE)).then_some((export.span.start, &**class))
    });
    if let Some((start, class)) = class {
        diagnostics.extend(diagnose_names(path, file, page, start, class));
    } else {
        let problem = format!("The page context has no exported class that extends `{BASE}`.");
        let fix = format!("Write the page context as an exported class that extends `{BASE}`.");
        diagnostics.push(Diagnostic::ian_lint(path, 1, 1, RULE, problem, fix));
    }
    if let Some(constant) = file.consts().find(|constant| constant.id.name == INITIAL) {
        if !type_name(&constant).is_some_and(|name| imports(file, TYPES).any(|(_, local)| local == name)) {
            let (line, column) = file.position(constant.declarator.span.start);
            let problem = format!("The type of `{INITIAL}` does not come from `{TYPES}`.");
            let fix = format!("Give `{INITIAL}` the store type from `{TYPES}`.");
            diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
        }
    } else if !class.is_some_and(|(_, class)| has_no_store(class)) {
        let problem = format!("The page context has no constant `{INITIAL}`.");
        let fix = format!("Declare `const {INITIAL}` with the store type from `{TYPES}`.");
        diagnostics.push(Diagnostic::ian_lint(path, 1, 1, RULE, problem, fix));
    }
    diagnostics
}

/// The names that come from the folder of the page: the class, the `name` property, and the registered page.
fn diagnose_names(path: &Path, file: &TsFile, page: &str, start: u32, class: &Class<'static>) -> Vec<Diagnostic> {
    let page_name = Case::Camel.convert(page);
    let class_name = format!("{}Page", Case::Pascal.convert(page));
    let export = format!("{page_name}Page");
    let (line, column) = file.position(start);
    let mut diagnostics = Vec::new();
    if !class.id.as_ref().is_some_and(|id| id.name == class_name.as_str()) {
        let problem = format!("The class of the page context does not have the name `{class_name}`.");
        let fix = format!("Name the class `{class_name}`.");
        diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
    }
    let has_name = class.body.body.iter().any(|member| {
        let ClassElement::PropertyDefinition(property) = member else { return false };
        let is_page_name = matches!(&property.value, Some(Expression::StringLiteral(value)) if file.string(value) == page_name);
        file.property_name(&property.key) == Some("name") && is_page_name
    });
    if !has_name {
        let problem = format!("The class `{class_name}` has no property `name` with the value `\"{page_name}\"`.");
        let fix = format!("Add `protected readonly name = \"{page_name}\";` to the class.");
        diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
    }
    // The page `register` imports `registerPage` with an alias, because its export has that name.
    let register = imports(file, PACKAGE).find(|(imported, _)| *imported == REGISTER).map_or(REGISTER, |(_, local)| local);
    let is_registered = file.consts().any(|constant| {
        let Expression::CallExpression(call) = constant.value else { return false };
        let [Argument::NewExpression(new)] = call.arguments.as_slice() else { return false };
        let is_register = matches!(&call.callee, Expression::Identifier(callee) if callee.name == register);
        let is_class = matches!(&new.callee, Expression::Identifier(created) if created.name == class_name.as_str());
        constant.exported && constant.id.name == export.as_str() && is_register && is_class
    });
    if !is_registered {
        let problem = format!("The page context does not export `{export}` as `{REGISTER}(new {class_name}())`.");
        let fix = format!("Add `export const {export} = {REGISTER}(new {class_name}());`.");
        diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
    }
    diagnostics
}

/// The class extends `PageContext<object>`.
fn has_no_store(class: &Class<'static>) -> bool {
    let arguments = class.heritage.as_ref().and_then(|heritage| heritage.type_arguments.as_ref());
    matches!(arguments.map(|arguments| arguments.params.as_slice()), Some([TSType::TSObjectKeyword(_)]))
}

/// The base class, when it is a plain name.
fn base_name(class: &Class<'static>) -> Option<&'static str> {
    let Expression::Identifier(base) = class.heritage.as_ref()?.expression.without_parentheses() else {
        return None;
    };
    Some(base.name.as_str())
}

/// The imported name and the local name of each `{x as y}` in the imports from `from`.
fn imports<'a>(file: &'a TsFile, from: &str) -> impl Iterator<Item = (&'a str, &'a str)> {
    let specifiers = file.imports().filter(move |(_, path)| *path == from).flat_map(|(import, _)| import.specifiers.iter().flatten());
    specifiers.filter_map(|specifier| {
        let ImportDeclarationSpecifier::ImportSpecifier(specifier) = specifier else { return None };
        Some((specifier.imported.name().as_str(), specifier.local.name.as_str()))
    })
}

/// The name of the type of the constant. The type of an arrow function is its return type. A type is a plain name:
/// `Type` and `Type<T>`, and not `A.Type`.
fn type_name(constant: &Const) -> Option<&'static str> {
    let annotation = if let Expression::ArrowFunctionExpression(arrow) = constant.value {
        &arrow.return_type
    } else {
        &constant.declarator.type_annotation
    };
    let TSType::TSTypeReference(reference) = &annotation.as_ref()?.type_annotation else { return None };
    let TSTypeName::IdentifierReference(name) = &reference.type_name else { return None };
    Some(name.name.as_str())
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

    fn problems(found: &[Diagnostic]) -> Vec<&str> {
        found.iter().map(|item| item.problem.as_str()).collect()
    }

    const SOURCE: &str = "\
import {Logger, PageContext} from \"ian-framework-fe\";
import type {LoginPageStore} from \"./type\";

const initialState = (): LoginPageStore => ({email: \"\"});

export class LoginPage extends PageContext<LoginPageStore> {
    protected readonly name = \"login\";

    constructor() {
        super(initialState());
    }
}

export const loginPage = registerPage(new LoginPage());
";

    #[test]
    fn a_page_context_with_the_class_and_the_initial_state_passes() {
        assert!(diagnostics("src/page/login/context.ts", SOURCE).is_empty());
        let constant = SOURCE.replace("const initialState = (): LoginPageStore => ({email: \"\"});", "const initialState: LoginPageStore = {email: \"\"};");
        assert!(diagnostics("src/page/login/context.ts", &constant).is_empty());
    }

    #[test]
    fn a_file_that_is_not_a_page_context_passes() {
        let source = "export const value = 1;\n";
        for path in ["src/page/login/type.ts", "src/page/login/Main/context.ts", "src/module/login/context.ts"] {
            assert!(diagnostics(path, source).is_empty());
        }
    }

    #[test]
    fn a_nested_page_and_the_root_page_are_checked() {
        let nested = SOURCE
            .replace("LoginPage", "ClientDetailPage")
            .replace("loginPage", "clientDetailPage")
            .replace("\"login\"", "\"clientDetail\"");
        assert!(diagnostics("src/page/user-layout/client-detail/context.ts", &nested).is_empty());
        let root = SOURCE.replace("LoginPage", "MainPage").replace("loginPage", "mainPage").replace("\"login\"", "\"main\"");
        assert!(diagnostics("src/page/context.ts", &root).is_empty());
        assert_eq!(diagnostics("src/page/context.ts", "export const value = 1;\n").len(), 3);
    }

    #[test]
    fn a_page_context_with_names_that_are_not_from_the_folder_fails() {
        let alias = SOURCE
            .replace("{Logger, PageContext}", "{Logger, PageContext, registerPage as register}")
            .replace("loginPage = registerPage", "loginPage = register");
        assert!(diagnostics("src/page/login/context.ts", &alias).is_empty());
        let source = SOURCE.replace("loginPage = registerPage", "loginPage = register");
        let found = diagnostics("src/page/login/context.ts", &source);
        assert_eq!(problems(&found), ["The page context does not export `loginPage` as `registerPage(new LoginPage())`."]);
        assert_eq!(found[0].line, 6);
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Add `export const loginPage = registerPage(new LoginPage());`.");
        let renamed = diagnostics("src/page/sign-in/context.ts", SOURCE);
        assert_eq!(
            problems(&renamed),
            [
                "The class of the page context does not have the name `SignInPage`.",
                "The class `SignInPage` has no property `name` with the value `\"signIn\"`.",
                "The page context does not export `signInPage` as `registerPage(new SignInPage())`.",
            ]
        );
    }

    #[test]
    fn a_page_context_with_no_class_and_no_initial_state_fails() {
        let source = "\
import {Logger} from \"ian-framework-fe\";

class LoginPage extends PageContext<object> {}
";
        let found = diagnostics("src/page/login/context.ts", source);
        assert_eq!(
            problems(&found),
            [
                "The page context does not import `PageContext` from `ian-framework-fe`.",
                "The page context has no exported class that extends `PageContext`.",
                "The page context has no constant `initialState`.",
            ]
        );
        assert!(found.iter().all(|item| item.rule.id == "page-context"));
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Import `PageContext` from `ian-framework-fe`.");
        assert_eq!(found[1].fix.as_deref().unwrap_or_default(), "Write the page context as an exported class that extends `PageContext`.");
        assert_eq!(found[2].fix.as_deref().unwrap_or_default(), "Declare `const initialState` with the store type from `./type`.");
    }

    #[test]
    fn an_initial_state_with_a_type_that_is_not_from_types_fails() {
        for line in [
            "const initialState = () => ({email: \"\"});",
            "const initialState = (): Local => ({email: \"\"});",
            "const initialState: object = {};",
        ] {
            let source = SOURCE.replace("const initialState = (): LoginPageStore => ({email: \"\"});", line);
            let found = diagnostics("src/page/login/context.ts", &source);
            assert_eq!(problems(&found), ["The type of `initialState` does not come from `./type`."]);
            assert_eq!(found[0].line, 4);
            assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Give `initialState` the store type from `./type`.");
        }
    }

    #[test]
    fn a_page_context_with_no_store_and_no_initial_state_passes() {
        let source = "\
import {PageContext} from \"ian-framework-fe\";

export class LayoutPage extends PageContext<object> {
    protected readonly name = \"layout\";

    constructor() {
        super({});
    }
}

export const layoutPage = registerPage(new LayoutPage());
";
        assert!(diagnostics("src/page/layout/context.ts", source).is_empty());
    }

    #[test]
    fn a_page_context_with_a_store_and_no_initial_state_fails() {
        let source = "\
import {PageContext} from \"ian-framework-fe\";
import type {LoginPageStore} from \"./type\";

export class LoginPage extends PageContext<LoginPageStore> {
    protected readonly name = \"login\";
}

export const loginPage = registerPage(new LoginPage());
";
        let found = diagnostics("src/page/login/context.ts", source);
        assert_eq!(problems(&found), ["The page context has no constant `initialState`."]);
    }
}
