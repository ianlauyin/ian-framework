use std::path::Path;

use ian_lint::rule::ts::page_context::diagnose;
use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::ts::TsFile;

fn diagnostics(path: &str, source: &str) -> Vec<Diagnostic> {
    let path = Path::new(path);
    diagnose(path, &TsFile::parse(path, source).unwrap())
}

fn problems(found: &[Diagnostic]) -> Vec<&str> {
    found.iter().map(|item| item.problem.as_str()).collect()
}

const SOURCE: &str = "\
import {Logger, PageContext} from \"ian-framework-fe\";
import type {LoginPageStore} from \"./type\";

class LoginPage extends PageContext<LoginPageStore> {
    protected readonly name = \"login\";

    protected initialState(): LoginPageStore {
        return {email: \"\"};
    }
}

export const loginPage = registerPage(new LoginPage());
";

#[test]
fn a_page_context_with_the_class_passes() {
    assert!(diagnostics("src/page/login/context.ts", SOURCE).is_empty());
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
    assert_eq!(diagnostics("src/page/context.ts", "export const value = 1;\n").len(), 2);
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
    assert_eq!(found[0].line, 4);
    assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Add `export const loginPage = registerPage(new LoginPage());`.");
    let renamed = diagnostics("src/page/sign-in/context.ts", SOURCE);
    assert_eq!(
        problems(&renamed),
        [
            "The class of the page context does not have the name `SignInPage`.",
            "The page context does not export `signInPage` as `registerPage(new SignInPage())`.",
        ]
    );
}

#[test]
fn a_page_context_with_an_exported_class_fails() {
    let found = diagnostics("src/page/login/context.ts", &SOURCE.replace("class LoginPage", "export class LoginPage"));
    assert_eq!(problems(&found), ["The class of the page context has an export."]);
    assert_eq!(found[0].line, 4);
    assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Remove `export` from the class. Use `loginPage` in other files.");
}

#[test]
fn a_page_context_with_other_code_fails() {
    for line in [
        "const LIMIT = 5;",
        "let count = 0;",
        "type Field = string;",
        "interface Params {}",
        "function format() {}",
        "class Other {}",
        "export const otherPage = registerPage(new LoginPage());",
        "export {LoginPage};",
        "export * from \"./type\";",
        "loginPage.provide;",
    ] {
        let found = diagnostics("src/page/login/context.ts", &format!("{SOURCE}{line}\n"));
        assert_eq!(problems(&found), ["The page context has code that is not the page class or its registration."], "{line}");
        assert_eq!(found[0].line, 13);
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Move the code to a field of the class, or to `util` next to `context.ts`.");
    }
}

#[test]
fn a_page_context_with_no_class_fails() {
    let source = "\
import {Logger} from \"ian-framework-fe\";

class LoginPage {}
";
    let found = diagnostics("src/page/login/context.ts", source);
    assert_eq!(
        problems(&found),
        [
            "The page context does not import `PageContext` from `ian-framework-fe`.",
            "The page context has no class that extends `PageContext`.",
        ]
    );
    assert!(found.iter().all(|item| item.rule.id == "page-context"));
    assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Import `PageContext` from `ian-framework-fe`, with no alias.");
    assert_eq!(
        found[1].fix.as_deref().unwrap_or_default(),
        "Write the page context as `class LoginPage extends PageContext<LoginPageStore>`."
    );
}
