// A method of a class that extends `PageContext` or `Module` is an arrow function.
// Write the method as a class method.
// Why a lint rule: An arrow function property is an instance field. It is not on the prototype, so a subclass cannot override it and call `super`.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::place::in_tests;
use crate::file::ts::TsFile;
use crate::file::ts::function::Function;
use crate::file::ts::kind::Kind;
use crate::file::ts::node::Node;
use crate::file::ts::node::NodeIndex;
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "no-arrow-method",
    reason: "An arrow function property is an instance field. It is not on the prototype, so a subclass cannot override it and call `super`.",
};

const BASES: [&str; 2] = ["PageContext", "Module"];

pub fn diagnose(path: &Path, file: &TsFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    if in_tests(path, srcs) {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    for (class, node) in file.nodes.iter().enumerate() {
        if !matches!(node.kind, Kind::Class { extends: Some(base), .. } if BASES.contains(&base)) {
            continue;
        }
        for member in members(file, class) {
            let Kind::ClassProperty {
                name,
                value: Some(value),
                ..
            } = &member.kind
            else {
                continue;
            };
            if !function(file, *value).is_some_and(|function| function.is_arrow) {
                continue;
            }
            let name = if name.is_empty() {
                "A method".to_owned()
            } else {
                format!("`{name}`")
            };
            diagnostics.push(Diagnostic::new(
                path,
                member.line,
                member.column,
                RULE,
                format!("{name} is an arrow function."),
                "Write the method as a class method.",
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

/// The members of the class at `class`.
fn members<'f, 'a>(file: &'f TsFile<'a>, class: NodeIndex) -> impl Iterator<Item = &'f Node<'a>> {
    let bodies = children(file, class).filter(|(_, node)| matches!(node.kind, Kind::ClassBody));
    bodies
        .flat_map(move |(body, _)| children(file, body))
        .map(|(_, member)| member)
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
