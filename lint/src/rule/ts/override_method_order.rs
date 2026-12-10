// The override method `{name}` is before the constructor, or after a method that is not an override.
// Move the override methods below the constructor and above the other methods of the class.
// Why a lint rule: That order keeps the constructor at the top of a class, and the methods that change the base class directly below it.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::place::in_tests;
use crate::file::ts::TsFile;
use crate::file::ts::kind::Kind;
use crate::file::ts::node::Node;
use crate::file::ts::node::NodeIndex;
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "override-method-order",
    reason: "That order keeps the constructor at the top of a class, and the methods that change the base class directly below it.",
};

pub fn diagnose(path: &Path, file: &TsFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    if in_tests(path, srcs) {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    for (class, node) in file.nodes.iter().enumerate() {
        if !matches!(node.kind, Kind::Class { .. }) {
            continue;
        }
        let methods: Vec<_> = members(file, class)
            .filter(|member| matches!(member.kind, Kind::ClassMethod { .. }))
            .collect();
        let constructor = methods.iter().position(|method| {
            matches!(
                method.kind,
                Kind::ClassMethod {
                    is_constructor: true,
                    ..
                }
            )
        });
        let mut other = false;
        for (index, method) in methods.iter().enumerate() {
            let Kind::ClassMethod {
                name,
                hash_name,
                is_constructor: false,
                is_override,
                ..
            } = method.kind
            else {
                continue;
            };
            if !is_override {
                other = true;
                continue;
            }
            let place = if constructor.is_some_and(|constructor| index < constructor) {
                "before the constructor"
            } else if other {
                "after a method that is not an override"
            } else {
                continue;
            };
            diagnostics.push(Diagnostic::new(path, method.line, method.column, RULE, format!("The override method {} is {place}.", method_name(hash_name, name)),
                "Move the override methods below the constructor and above the other methods of the class.",));
        }
    }
    diagnostics
}

fn method_name(hash_name: Option<&str>, name: &str) -> String {
    match hash_name {
        Some(name) => format!("`#{name}`"),
        None if name.is_empty() => "a method".to_owned(),
        None => format!("`{name}`"),
    }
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
