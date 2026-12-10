// A top-level declaration is an arrow function.
// Write a `function` declaration.
// Why a lint rule: A `function` declaration is hoisted, so the private functions can be below the exported items.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::ts::TsFile;
use crate::file::ts::declared::Declared;
use crate::file::ts::function::Function;
use crate::file::ts::kind::Kind;
use crate::file::ts::node::Node;
use crate::file::ts::node::NodeIndex;
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "no-top-level-arrow",
    reason: "A `function` declaration is hoisted, so the private functions can be below the exported items.",
};

const FIX: &str = "Write a `function` declaration.";

const ALLOWED: [&str; 2] = ["initialState", "initialStore"];

pub fn diagnose(path: &Path, file: &TsFile, _srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for (statement, node) in children(file, 0) {
        if matches!(node.kind, Kind::ExportDefault) {
            let is_arrow = children(file, statement).next().is_some_and(
                |(_, value)| matches!(&value.kind, Kind::Function(function) if function.is_arrow),
            );
            if is_arrow {
                diagnostics.push(Diagnostic::new(
                    path,
                    node.line,
                    node.column,
                    RULE,
                    "The default export is an arrow function.",
                    FIX,
                ));
            }
            continue;
        }
        let (variables, _) = declaration(file, statement);
        if !matches!(&file.nodes[variables].kind, Kind::Variables { .. }) {
            continue;
        }
        for (_, declarator) in children(file, variables) {
            let Kind::Declarator {
                declared,
                init: Some(init),
                ..
            } = &declarator.kind
            else {
                continue;
            };
            if !function(file, *init).is_some_and(|function| function.is_arrow) {
                continue;
            }
            let name = if let Declared::Name(name) = declared {
                Some(name.text)
            } else {
                None
            };
            if name.is_some_and(|name| ALLOWED.contains(&name)) {
                continue;
            }
            let name = name.map_or_else(
                || "A top-level declaration".to_owned(),
                |name| format!("`{name}`"),
            );
            diagnostics.push(Diagnostic::new(
                path,
                declarator.line,
                declarator.column,
                RULE,
                format!("{name} is an arrow function."),
                FIX,
            ));
        }
    }
    diagnostics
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

/// The expression at `index`, without the parentheses around it.
fn without_parentheses(file: &TsFile, mut index: NodeIndex) -> NodeIndex {
    while let Kind::Parenthesized { inner } = file.nodes[index].kind {
        index = inner;
    }
    index
}

/// The function that is the value of the expression at `index`. Parentheses around it are ignored.
fn function<'f, 'a>(file: &'f TsFile<'a>, index: NodeIndex) -> Option<&'f Function<'a>> {
    let Kind::Function(function) = &file.nodes[without_parentheses(file, index)].kind else {
        return None;
    };
    Some(function)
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
