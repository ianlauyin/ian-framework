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
    reason: "Each page context has the same shape, and the store type of a page is in one file.",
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
    if !imports(file, PACKAGE)
        .iter()
        .any(|(imported, local)| *imported == BASE && *local == BASE)
    {
        diagnostics.push(Diagnostic::new(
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
        let Kind::Class {
            extends: Some(BASE),
            extends_types,
            ..
        } = &file.nodes[class].kind
        else {
            return None;
        };
        Some(extends_types)
    });
    if class.is_none() {
        diagnostics.push(Diagnostic::new(
            path,
            1,
            1,
            RULE,
            format!("The page context has no exported class that extends `{BASE}`."),
            format!("Write the page context as an exported class that extends `{BASE}`."),
        ));
    }
    let has_no_store = class.is_some_and(
        |types| matches!(types[..], [only] if matches!(&file.nodes[only].kind, Kind::ObjectKeyword)),
    );
    match constant(file, INITIAL) {
        Constant::Absent if has_no_store => {}
        Constant::Absent => diagnostics.push(Diagnostic::new(
            path,
            1,
            1,
            RULE,
            format!("The page context has no constant `{INITIAL}`."),
            format!("Declare `const {INITIAL}` with the store type from `{TYPES}`."),
        )),
        Constant::Untyped(declarator) => {
            report_type(&mut diagnostics, path, &file.nodes[declarator]);
        }
        Constant::Typed(declarator, name) => {
            if !imports(file, TYPES).iter().any(|(_, local)| *local == name) {
                report_type(&mut diagnostics, path, &file.nodes[declarator]);
            }
        }
    }
    diagnostics
}

fn report_type(diagnostics: &mut Vec<Diagnostic>, path: &Path, declarator: &Node) {
    diagnostics.push(Diagnostic::new(
        path,
        declarator.line,
        declarator.column,
        RULE,
        format!("The type of `{INITIAL}` does not come from `{TYPES}`."),
        format!("Give `{INITIAL}` the store type from `{TYPES}`."),
    ));
}

/// The nodes directly in the node at `index`, in the order of the source.
fn children<'f, 'a>(
    file: &'f TsFile<'a>,
    index: NodeIndex,
) -> impl Iterator<Item = (NodeIndex, &'f Node<'a>)> {
    let descendants = file
        .nodes
        .iter()
        .enumerate()
        .skip(index + 1)
        .take_while(move |(_, node)| node.parent >= Some(index));
    descendants.filter(move |(_, node)| node.parent == Some(index))
}

/// The top-level declarations, and if each is exported with `export`.
fn declarations<'f, 'a>(
    file: &'f TsFile<'a>,
) -> impl Iterator<Item = (NodeIndex, &'f Node<'a>, bool)> {
    children(file, 0).filter_map(move |(index, node)| {
        if matches!(node.kind, Kind::Export) {
            children(file, index)
                .next()
                .map(|(declaration, exported)| (declaration, exported, true))
        } else {
            Some((index, node, false))
        }
    })
}

/// The imported name and the local name of each `{x as y}` in the imports from `specifier`.
fn imports<'a>(file: &TsFile<'a>, specifier: &str) -> Vec<(&'a str, &'a str)> {
    let mut names = Vec::new();
    for (import, node) in children(file, 0) {
        if !matches!(node.kind, Kind::Import { from, .. } if from == specifier) {
            continue;
        }
        for (_, item) in children(file, import) {
            if let Kind::ImportName {
                imported, local, ..
            } = item.kind
            {
                names.push((imported, local));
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
fn constant<'a>(file: &TsFile<'a>, name: &str) -> Constant<'a> {
    for (variables, node, _) in declarations(file) {
        if !matches!(node.kind, Kind::Variables { is_const: true, .. }) {
            continue;
        }
        for (declarator, node) in children(file, variables) {
            let Kind::Declarator {
                declared: Declared::Name(declared),
                type_annotation,
                init,
            } = &node.kind
            else {
                continue;
            };
            if declared.text != name {
                continue;
            }
            let annotation = match init.map(|init| &file.nodes[init].kind) {
                Some(Kind::Function(function)) if function.is_arrow => function.return_type,
                _ => *type_annotation,
            };
            // A type is a plain name: `Type` and `Type<T>`, and not `A.Type`.
            return match annotation.map(|annotation| &file.nodes[annotation].kind) {
                Some(Kind::TypeReference { name }) if !name.contains('.') => {
                    Constant::Typed(declarator, name)
                }
                _ => Constant::Untyped(declarator),
            };
        }
    }
    Constant::Absent
}

/// The declaration of the top-level statement at `index`, and if it is exported with `export`.
fn declaration(file: &TsFile, index: NodeIndex) -> (NodeIndex, bool) {
    if matches!(file.nodes[index].kind, Kind::Export)
        && let Some((declaration, _)) = children(file, index).next()
    {
        (declaration, true)
    } else {
        (index, false)
    }
}
