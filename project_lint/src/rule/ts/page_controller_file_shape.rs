// The page context does not import `PageController` from `ian-framework-frontend`.
// Import `PageController` from `ian-framework-frontend`.
// The page context has no exported class that extends `PageController`.
// Write the page context as an exported class that extends `PageController`.
// The page context has no constant `initialState`.
// Declare `const initialState` with the store type from `./types`.
// The type of `initialState` does not come from `./types`.
// Give `initialState` the store type from `./types`.
// The class of the page context does not have the name `{class}`.
// Name the class `{class}`.
// The class `{class}` has no property `logName` with the value `"{name}"`.
// Add `protected readonly logName = "{name}";` to the class.
// The page context does not export `{export}` as `createPageBinding(new {class}())`.
// Add `export const {export} = createPageBinding(new {class}());`.
// Why a lint rule: Each page context has the same shape, and the store type of a page is in one file.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::case::NameCase;
use crate::file::place::PackageRelativePath;
use crate::file::ts::ParsedTypeScriptFile;
use crate::file::ts::declared::DeclarationKind;
use crate::file::ts::kind::TsNodeKind;
use crate::file::ts::node::NodeIndex;
use crate::file::ts::node::TsNode;
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "page-controller-file-shape",
    reason: Some("Each page context has the same shape, and the store type of a page is in one file."),
};

const BASE: &str = "PageController";
const PACKAGE: &str = "ian-framework-frontend";
const INITIAL: &str = "initialState";
const TYPES: &str = "./types";
const REGISTER: &str = "createPageBinding";
/// The name of the root page: `controller.ts` directly in `page`.
const ROOT_PAGE: &str = "main";

pub fn diagnose(path: &Path, file: &ParsedTypeScriptFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let place = PackageRelativePath::new(path, srcs);
    let parts = place.parts();
    let ["page", pages @ .., "controller.ts"] = &*parts else {
        return Vec::new();
    };
    // A page is a folder with a name that starts with a lowercase letter, with only pages between it and `page`.
    if !pages.iter().all(|name| name.starts_with(|first: char| first.is_ascii_lowercase())) {
        return Vec::new();
    }
    let page = pages.last().copied().unwrap_or(ROOT_PAGE);
    let mut diagnostics = Vec::new();
    if !imports(file, PACKAGE).iter().any(|(imported, local)| *imported == BASE && *local == BASE) {
        diagnostics.push(Diagnostic::ian_project_lint(
            path,
            1,
            1,
            RULE,
            format!("The page context does not import `{BASE}` from `{PACKAGE}`."),
            format!("Import `{BASE}` from `{PACKAGE}`."),
        ));
    }
    // The exported class, with the types in `extends PageController<...>`.
    let class = children(file, 0).find_map(|(statement, node)| {
        let (class, true) = declaration(file, statement) else {
            return None;
        };
        let TsNodeKind::Class { name, extends, extends_types, .. } = file.kind(class) else {
            return None;
        };
        (extends.as_deref() == Some(BASE)).then_some((class, node, name.as_deref().unwrap_or_default(), extends_types))
    });
    if let Some((class, node, name, _)) = class {
        check_names(&mut diagnostics, path, file, page, class, node, name);
    }
    let class = class.map(|(_, _, _, types)| types);
    if class.is_none() {
        diagnostics.push(Diagnostic::ian_project_lint(
            path,
            1,
            1,
            RULE,
            format!("The page context has no exported class that extends `{BASE}`."),
            format!("Write the page context as an exported class that extends `{BASE}`."),
        ));
    }
    let has_no_store = class.is_some_and(|types| matches!(types[..], [only] if matches!(file.kind(only), TsNodeKind::ObjectKeyword)));
    match constant(file, INITIAL) {
        Constant::Absent if has_no_store => {}
        Constant::Absent => diagnostics.push(Diagnostic::ian_project_lint(
            path,
            1,
            1,
            RULE,
            format!("The page context has no constant `{INITIAL}`."),
            format!("Declare `const {INITIAL}` with the store type from `{TYPES}`."),
        )),
        Constant::Untyped(declarator) => {
            if let Some(declarator) = file.nodes.get(declarator) {
                report_type(&mut diagnostics, path, declarator);
            }
        }
        Constant::Typed(declarator, name) => {
            if !imports(file, TYPES).iter().any(|(_, local)| *local == name)
                && let Some(declarator) = file.nodes.get(declarator)
            {
                report_type(&mut diagnostics, path, declarator);
            }
        }
    }
    diagnostics
}

/// The names that come from the folder of the page: the class, the `logName` property, and the registered page.
fn check_names(diagnostics: &mut Vec<Diagnostic>, path: &Path, file: &ParsedTypeScriptFile, page: &str, class: NodeIndex, node: &TsNode, found_name: &str) {
    let page_name = NameCase::LowerCamel.convert(page);
    let class_name = format!("{}Page", NameCase::PascalCase.convert(page));
    let export = format!("{page_name}Page");
    if found_name != class_name {
        diagnostics.push(Diagnostic::ian_project_lint(
            path,
            node.line,
            node.column,
            RULE,
            format!("The class of the page context does not have the name `{class_name}`."),
            format!("Name the class `{class_name}`."),
        ));
    }
    let properties = children(file, class)
        .filter(|(_, child)| matches!(child.kind, TsNodeKind::ClassBody))
        .flat_map(|(body, _)| children(file, body));
    let has_name = properties.into_iter().any(|(_, property)| {
        let TsNodeKind::ClassProperty { name, value: Some(value), .. } = &property.kind else {
            return false;
        };
        name == "logName" && matches!(file.kind(*value), TsNodeKind::String { value } if *value == page_name)
    });
    if !has_name {
        diagnostics.push(Diagnostic::ian_project_lint(
            path,
            node.line,
            node.column,
            RULE,
            format!("The class `{class_name}` has no property `logName` with the value `\"{page_name}\"`."),
            format!("Add `protected readonly logName = \"{page_name}\";` to the class."),
        ));
    }
    // The page `register` imports `createPageBinding` with an alias, because its export has that name.
    let register = imports(file, PACKAGE).into_iter().find(|(imported, _)| *imported == REGISTER).map_or(REGISTER, |(_, local)| local);
    let is_registered = declarations(file).any(|(variables, declaration, exported)| {
        exported
            && matches!(declaration.kind, TsNodeKind::Variables { is_const: true, .. })
            && children(file, variables).any(|(_, declarator)| {
                let TsNodeKind::Declarator {
                    declared: DeclarationKind::Name(declared),
                    init: Some(init),
                    ..
                } = &declarator.kind
                else {
                    return false;
                };
                let TsNodeKind::Call { callee, arguments } = file.kind(*init) else {
                    return false;
                };
                let [argument] = arguments[..] else {
                    return false;
                };
                let TsNodeKind::New { callee: created, .. } = file.kind(argument) else {
                    return false;
                };
                declared.text == export
                    && matches!(file.kind(*callee), TsNodeKind::Identifier { name, .. } if *name == register)
                    && matches!(file.kind(*created), TsNodeKind::Identifier { name, .. } if *name == class_name)
            })
    });
    if !is_registered {
        diagnostics.push(Diagnostic::ian_project_lint(
            path,
            node.line,
            node.column,
            RULE,
            format!("The page context does not export `{export}` as `{REGISTER}(new {class_name}())`."),
            format!("Add `export const {export} = {REGISTER}(new {class_name}());`."),
        ));
    }
}

fn report_type(diagnostics: &mut Vec<Diagnostic>, path: &Path, declarator: &TsNode) {
    diagnostics.push(Diagnostic::ian_project_lint(
        path,
        declarator.line,
        declarator.column,
        RULE,
        format!("The type of `{INITIAL}` does not come from `{TYPES}`."),
        format!("Give `{INITIAL}` the store type from `{TYPES}`."),
    ));
}

/// The nodes directly in the node at `index`, in the order of the source.
fn children(file: &ParsedTypeScriptFile, index: NodeIndex) -> impl Iterator<Item = (NodeIndex, &TsNode)> {
    let descendants = file.nodes.iter().enumerate().skip(index + 1).take_while(move |(_, node)| node.parent >= Some(index));
    descendants.filter(move |(_, node)| node.parent == Some(index))
}

/// The top-level declarations, and if each is exported with `export`.
fn declarations(file: &ParsedTypeScriptFile) -> impl Iterator<Item = (NodeIndex, &TsNode, bool)> {
    children(file, 0).filter_map(move |(index, node)| {
        if matches!(node.kind, TsNodeKind::Export) {
            children(file, index).next().map(|(declaration, exported)| (declaration, exported, true))
        } else {
            Some((index, node, false))
        }
    })
}

/// The imported name and the local name of each `{x as y}` in the imports from `specifier`.
fn imports<'a>(file: &'a ParsedTypeScriptFile, specifier: &str) -> Vec<(&'a str, &'a str)> {
    let mut names = Vec::new();
    for (import, node) in children(file, 0) {
        if !matches!(&node.kind, TsNodeKind::Import { from, .. } if from == specifier) {
            continue;
        }
        for (_, item) in children(file, import) {
            if let TsNodeKind::ImportName { imported, local, .. } = &item.kind {
                names.push((imported.as_str(), local.as_str()));
            }
        }
    }
    names
}

enum Constant<'a> {
    Absent,
    Untyped(NodeIndex),
    Typed(NodeIndex, &'a str),
}

/// The declarator of the top-level constant `logName`, with the name of its type. The type of an arrow function is its
/// return type.
fn constant<'a>(file: &'a ParsedTypeScriptFile, name: &str) -> Constant<'a> {
    for (variables, node, _) in declarations(file) {
        if !matches!(node.kind, TsNodeKind::Variables { is_const: true, .. }) {
            continue;
        }
        for (declarator, child) in children(file, variables) {
            let TsNodeKind::Declarator {
                declared: DeclarationKind::Name(declared),
                type_annotation,
                init,
            } = &child.kind
            else {
                continue;
            };
            if declared.text != name {
                continue;
            }
            let annotation = match init.map(|init| file.kind(init)) {
                Some(TsNodeKind::Function(function)) if function.is_arrow => function.return_type,
                _ => *type_annotation,
            };
            // A type is a plain name: `Type` and `Type<T>`, and not `A.Type`.
            return match annotation.map(|annotation| file.kind(annotation)) {
                Some(TsNodeKind::TypeReference { name: type_name }) if !type_name.contains('.') => Constant::Typed(declarator, type_name),
                _ => Constant::Untyped(declarator),
            };
        }
    }
    Constant::Absent
}

/// The declaration of the top-level statement at `index`, and if it is exported with `export`.
fn declaration(file: &ParsedTypeScriptFile, index: NodeIndex) -> (NodeIndex, bool) {
    if matches!(file.kind(index), TsNodeKind::Export)
        && let Some((declaration, _)) = children(file, index).next()
    {
        (declaration, true)
    } else {
        (index, false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostic::Diagnostic;
    use crate::rule::ts::tests::with_srcs;
    use std::path::{Path, PathBuf};

    fn diagnostics(path: &str, source: &str) -> Vec<Diagnostic> {
        with_srcs(Path::new(path), source, &[PathBuf::from("web/src")], diagnose)
    }

    fn problems(found: &[Diagnostic]) -> Vec<&str> {
        found.iter().map(|item| item.problem.as_str()).collect()
    }

    const SOURCE: &str = "\
import {BrowserLogger, PageController} from \"ian-framework-frontend\";
import type {LoginPageStore} from \"./types\";

const initialState = (): LoginPageStore => ({email: \"\"});

export class LoginPage extends PageController<LoginPageStore> {
    protected readonly logName = \"login\";

    constructor() {
        super(initialState());
    }
}

export const loginPage = createPageBinding(new LoginPage());
";

    #[test]
    fn a_page_context_with_the_class_and_the_initial_state_passes() {
        assert!(diagnostics("web/src/page/login/controller.ts", SOURCE).is_empty());
        let constant = SOURCE.replace("const initialState = (): LoginPageStore => ({email: \"\"});", "const initialState: LoginPageStore = {email: \"\"};");
        assert!(diagnostics("web/src/page/login/controller.ts", &constant).is_empty());
    }

    #[test]
    fn a_page_controller_rejects_a_store_type_from_type() {
        let source = SOURCE.replace("\"./types\"", "\"./type\"");
        let found = diagnostics("web/src/page/login/controller.ts", &source);
        assert_eq!(problems(&found), ["The type of `initialState` does not come from `./types`."]);
    }

    #[test]
    fn a_file_that_is_not_a_page_context_passes() {
        let source = "export const value = 1;\n";
        for path in ["web/src/page/login/type.ts", "web/src/page/login/Main/controller.ts", "web/src/module/login/controller.ts"] {
            assert!(diagnostics(path, source).is_empty());
        }
    }

    #[test]
    fn a_nested_page_and_the_root_page_are_checked() {
        let nested = SOURCE
            .replace("LoginPage", "ClientDetailPage")
            .replace("loginPage", "clientDetailPage")
            .replace("\"login\"", "\"clientDetail\"");
        assert!(diagnostics("web/src/page/user-layout/client-detail/controller.ts", &nested).is_empty());
        let root = SOURCE.replace("LoginPage", "MainPage").replace("loginPage", "mainPage").replace("\"login\"", "\"main\"");
        assert!(diagnostics("web/src/page/controller.ts", &root).is_empty());
        assert_eq!(diagnostics("web/src/page/controller.ts", "export const value = 1;\n").len(), 3);
    }

    #[test]
    fn a_page_context_with_names_that_are_not_from_the_folder_fails() {
        let alias = SOURCE
            .replace("{BrowserLogger, PageController}", "{BrowserLogger, PageController, createPageBinding as register}")
            .replace("loginPage = createPageBinding", "loginPage = register");
        assert!(diagnostics("web/src/page/login/controller.ts", &alias).is_empty());
        let source = SOURCE.replace("loginPage = createPageBinding", "loginPage = register");
        let found = diagnostics("web/src/page/login/controller.ts", &source);
        assert_eq!(problems(&found), ["The page context does not export `loginPage` as `createPageBinding(new LoginPage())`."]);
        assert_eq!(found[0].line, 6);
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Add `export const loginPage = createPageBinding(new LoginPage());`.");
        let renamed = diagnostics("web/src/page/sign-in/controller.ts", SOURCE);
        assert_eq!(
            problems(&renamed),
            [
                "The class of the page context does not have the name `SignInPage`.",
                "The class `SignInPage` has no property `logName` with the value `\"signIn\"`.",
                "The page context does not export `signInPage` as `createPageBinding(new SignInPage())`.",
            ]
        );
    }

    #[test]
    fn a_page_context_with_no_class_and_no_initial_state_fails() {
        let source = "\
import {BrowserLogger} from \"ian-framework-frontend\";

class LoginPage extends PageController<object> {}
";
        let found = diagnostics("web/src/page/login/controller.ts", source);
        assert_eq!(
            problems(&found),
            [
                "The page context does not import `PageController` from `ian-framework-frontend`.",
                "The page context has no exported class that extends `PageController`.",
                "The page context has no constant `initialState`.",
            ]
        );
        assert!(found.iter().all(|item| item.rule.id == "page-controller-file-shape"));
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Import `PageController` from `ian-framework-frontend`.");
        assert_eq!(
            found[1].fix.as_deref().unwrap_or_default(),
            "Write the page context as an exported class that extends `PageController`."
        );
        assert_eq!(found[2].fix.as_deref().unwrap_or_default(), "Declare `const initialState` with the store type from `./types`.");
    }

    #[test]
    fn an_initial_state_with_a_type_that_is_not_from_types_fails() {
        for line in [
            "const initialState = () => ({email: \"\"});",
            "const initialState = (): Local => ({email: \"\"});",
            "const initialState: object = {};",
        ] {
            let source = SOURCE.replace("const initialState = (): LoginPageStore => ({email: \"\"});", line);
            let found = diagnostics("web/src/page/login/controller.ts", &source);
            assert_eq!(problems(&found), ["The type of `initialState` does not come from `./types`."]);
            assert_eq!(found[0].line, 4);
            assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Give `initialState` the store type from `./types`.");
        }
    }

    #[test]
    fn a_page_context_with_no_store_and_no_initial_state_passes() {
        let source = "\
import {PageController} from \"ian-framework-frontend\";

export class LayoutPage extends PageController<object> {
    protected readonly logName = \"layout\";

    constructor() {
        super({});
    }
}

export const layoutPage = createPageBinding(new LayoutPage());
";
        assert!(diagnostics("web/src/page/layout/controller.ts", source).is_empty());
    }

    #[test]
    fn a_page_context_with_a_store_and_no_initial_state_fails() {
        let source = "\
import {PageController} from \"ian-framework-frontend\";
import type {LoginPageStore} from \"./types\";

export class LoginPage extends PageController<LoginPageStore> {
    protected readonly logName = \"login\";
}

export const loginPage = createPageBinding(new LoginPage());
";
        let found = diagnostics("web/src/page/login/controller.ts", source);
        assert_eq!(problems(&found), ["The page context has no constant `initialState`."]);
    }
}
