// The private method `{name}` is before a method that is not private.
// Move the private methods below all the other methods of the class.
// Why a lint rule: That order keeps the public methods of a class in one place.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::place::in_tests;
use crate::file::ts::TsFile;
use crate::file::ts::kind::Kind;
use crate::file::ts::node::Node;
use crate::file::ts::node::NodeIndex;
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "private-method-order",
    reason: Some("That order keeps the public methods of a class in one place."),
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
        let methods: Vec<_> = members(file, class).filter(|member| matches!(member.kind, Kind::ClassMethod { .. })).collect();
        let Some(last) = methods.iter().rposition(|method| !matches!(method.kind, Kind::ClassMethod { is_private: true, .. })) else {
            continue;
        };
        for method in methods.iter().take(last) {
            let Kind::ClassMethod {
                name, hash_name, is_private: true, ..
            } = &method.kind
            else {
                continue;
            };
            diagnostics.push(Diagnostic::ian_lint(
                path,
                method.line,
                method.column,
                RULE,
                format!("The private method {} is before a method that is not private.", method_name(hash_name.as_deref(), name)),
                "Move the private methods below all the other methods of the class.",
            ));
        }
    }
    diagnostics
}

fn method_name(hash_name: Option<&str>, name: &str) -> String {
    match hash_name {
        Some(hash_name) => format!("`#{hash_name}`"),
        None if name.is_empty() => "a method".to_owned(),
        None => format!("`{name}`"),
    }
}

/// The nodes directly in the node at `index`, in the order of the source.
fn children(file: &TsFile, index: NodeIndex) -> impl Iterator<Item = (NodeIndex, &Node)> {
    let descendants = file.nodes.iter().enumerate().skip(index + 1).take_while(move |(_, node)| node.parent >= Some(index));
    descendants.filter(move |(_, node)| node.parent == Some(index))
}

/// The members of the class at `class`.
fn members(file: &TsFile, class: NodeIndex) -> impl Iterator<Item = &Node> {
    let bodies = children(file, class).filter(|(_, node)| matches!(node.kind, Kind::ClassBody));
    bodies.flat_map(move |(body, _)| children(file, body)).map(|(_, member)| member)
}
