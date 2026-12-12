// The page context does not import `PageContext` from `ian-framework-fe`.
// Import `PageContext` from `ian-framework-fe`.
// The page context has no exported class that extends `PageContext`.
// Write the page context as an exported class that extends `PageContext`.
// The page context has no constant `initialState`.
// Declare `const initialState` with the store type from `./type`.
// The type of `initialState` does not come from `./type`.
// Give `initialState` the store type from `./type`.
// Why a lint rule: Each page context has the same shape, and the store type of a page is in one file.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::place::Place;
use crate::file::ts::TsFile;
use crate::file::ts::declared::Declared;
use crate::file::ts::kind::Kind;
use crate::file::ts::node::Node;
use crate::file::ts::node::NodeIndex;
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "page-context",
    reason: Some("Each page context has the same shape, and the store type of a page is in one file."),
};

const BASE: &str = "PageContext";
const PACKAGE: &str = "ian-framework-fe";
const INITIAL: &str = "initialState";
const TYPES: &str = "./type";

pub fn diagnose(path: &Path, file: &TsFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let place = Place::new(path, srcs);
    let ["page", _, "context.ts"] = place.parts()[..] else {
        return Vec::new();
    };
    let mut diagnostics = Vec::new();
    if !imports(file, PACKAGE).iter().any(|(imported, local)| *imported == BASE && *local == BASE) {
        diagnostics.push(Diagnostic::ian_lint(
            path,
            1,
            1,
            RULE,
            format!("The page context does not import `{BASE}` from `{PACKAGE}`."),
            format!("Import `{BASE}` from `{PACKAGE}`."),
        ));
    }
    // The types in `extends PageContext<...>` of the exported class.
    let class = children(file, 0).find_map(|(statement, _)| {
        let (class, true) = declaration(file, statement) else {
            return None;
        };
        let Kind::Class { extends, extends_types, .. } = file.kind(class) else {
            return None;
        };
        (extends.as_deref() == Some(BASE)).then_some(extends_types)
    });
    if class.is_none() {
        diagnostics.push(Diagnostic::ian_lint(
            path,
            1,
            1,
            RULE,
            format!("The page context has no exported class that extends `{BASE}`."),
            format!("Write the page context as an exported class that extends `{BASE}`."),
        ));
    }
    let has_no_store = class.is_some_and(|types| matches!(types[..], [only] if matches!(file.kind(only), Kind::ObjectKeyword)));
    match constant(file, INITIAL) {
        Constant::Absent if has_no_store => {}
        Constant::Absent => diagnostics.push(Diagnostic::ian_lint(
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

fn report_type(diagnostics: &mut Vec<Diagnostic>, path: &Path, declarator: &Node) {
    diagnostics.push(Diagnostic::ian_lint(
        path,
        declarator.line,
        declarator.column,
        RULE,
        format!("The type of `{INITIAL}` does not come from `{TYPES}`."),
        format!("Give `{INITIAL}` the store type from `{TYPES}`."),
    ));
}

/// The nodes directly in the node at `index`, in the order of the source.
fn children(file: &TsFile, index: NodeIndex) -> impl Iterator<Item = (NodeIndex, &Node)> {
    let descendants = file.nodes.iter().enumerate().skip(index + 1).take_while(move |(_, node)| node.parent >= Some(index));
    descendants.filter(move |(_, node)| node.parent == Some(index))
}

/// The top-level declarations, and if each is exported with `export`.
fn declarations(file: &TsFile) -> impl Iterator<Item = (NodeIndex, &Node, bool)> {
    children(file, 0).filter_map(move |(index, node)| {
        if matches!(node.kind, Kind::Export) {
            children(file, index).next().map(|(declaration, exported)| (declaration, exported, true))
        } else {
            Some((index, node, false))
        }
    })
}

/// The imported name and the local name of each `{x as y}` in the imports from `specifier`.
fn imports<'a>(file: &'a TsFile, specifier: &str) -> Vec<(&'a str, &'a str)> {
    let mut names = Vec::new();
    for (import, node) in children(file, 0) {
        if !matches!(&node.kind, Kind::Import { from, .. } if from == specifier) {
            continue;
        }
        for (_, item) in children(file, import) {
            if let Kind::ImportName { imported, local, .. } = &item.kind {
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

/// The declarator of the top-level constant `name`, with the name of its type. The type of an arrow function is its
/// return type.
fn constant<'a>(file: &'a TsFile, name: &str) -> Constant<'a> {
    for (variables, node, _) in declarations(file) {
        if !matches!(node.kind, Kind::Variables { is_const: true, .. }) {
            continue;
        }
        for (declarator, child) in children(file, variables) {
            let Kind::Declarator {
                declared: Declared::Name(declared),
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
                Some(Kind::Function(function)) if function.is_arrow => function.return_type,
                _ => *type_annotation,
            };
            // A type is a plain name: `Type` and `Type<T>`, and not `A.Type`.
            return match annotation.map(|annotation| file.kind(annotation)) {
                Some(Kind::TypeReference { name: type_name }) if !type_name.contains('.') => Constant::Typed(declarator, type_name),
                _ => Constant::Untyped(declarator),
            };
        }
    }
    Constant::Absent
}

/// The declaration of the top-level statement at `index`, and if it is exported with `export`.
fn declaration(file: &TsFile, index: NodeIndex) -> (NodeIndex, bool) {
    if matches!(file.kind(index), Kind::Export)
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
import {Logger, PageContext} from \"ian-framework-fe\";
import type {LoginPageStore} from \"./type\";

const initialState = (): LoginPageStore => ({email: \"\"});

export class LoginPage extends PageContext<LoginPageStore> {
    constructor() {
        super(initialState());
    }
}

export const loginPage = new LoginPage();
";

    #[test]
    fn a_page_context_with_the_class_and_the_initial_state_passes() {
        assert!(diagnostics("web/src/page/login/context.ts", SOURCE).is_empty());
        let constant = SOURCE.replace("const initialState = (): LoginPageStore => ({email: \"\"});", "const initialState: LoginPageStore = {email: \"\"};");
        assert!(diagnostics("web/src/page/login/context.ts", &constant).is_empty());
    }

    #[test]
    fn a_file_that_is_not_a_page_context_passes() {
        let source = "export const value = 1;\n";
        for path in [
            "web/src/page/login/type.ts",
            "web/src/page/context.ts",
            "web/src/page/layout/home/context.ts",
            "web/src/module/login/context.ts",
        ] {
            assert!(diagnostics(path, source).is_empty());
        }
    }

    #[test]
    fn a_page_context_with_no_class_and_no_initial_state_fails() {
        let source = "\
import {Logger} from \"ian-framework-fe\";

class LoginPage extends PageContext<object> {}
";
        let found = diagnostics("web/src/page/login/context.ts", source);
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
            let found = diagnostics("web/src/page/login/context.ts", &source);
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
    constructor() {
        super({});
    }
}
";
        assert!(diagnostics("web/src/page/layout/context.ts", source).is_empty());
    }

    #[test]
    fn a_page_context_with_a_store_and_no_initial_state_fails() {
        let source = "\
import {PageContext} from \"ian-framework-fe\";
import type {LoginPageStore} from \"./type\";

export class LoginPage extends PageContext<LoginPageStore> {}
";
        let found = diagnostics("web/src/page/login/context.ts", source);
        assert_eq!(problems(&found), ["The page context has no constant `initialState`."]);
    }
}
