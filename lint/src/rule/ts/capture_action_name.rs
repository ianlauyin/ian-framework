// The action name of `Logger.capture` is not `{name}`.
// Write the action name as the page name, `/`, and the name of the method.
// Why a lint rule: The action name in a log event gives the page and the method that made the event.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::place::in_tests;
use crate::file::ts::TsFile;
use crate::file::ts::kind::Kind;
use crate::file::ts::node::NodeIndex;
use crate::rule::Rule;
use std::iter;

pub const RULE: Rule = Rule {
    id: "capture-action-name",
    reason: "The action name in a log event gives the page and the method that made the event.",
};

const BASE: &str = "PageContext";
const SUFFIX: &str = "Page";

pub fn diagnose(path: &Path, file: &TsFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    if in_tests(path, srcs) {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    for (call, node) in file.nodes.iter().enumerate() {
        let Kind::Call { callee, arguments } = &node.kind else {
            continue;
        };
        if !is_capture(file, *callee) {
            continue;
        }
        let Some(expected) = action_name(file, call) else {
            continue;
        };
        let first = arguments.first();
        let found = first.and_then(|first| {
            if let Kind::String { value } = &file.nodes[*first].kind {
                Some(*value)
            } else {
                None
            }
        });
        if found != Some(expected.as_str()) {
            let at = first.map_or(node, |first| &file.nodes[*first]);
            diagnostics.push(Diagnostic::new(
                path,
                at.line,
                at.column,
                RULE,
                format!("The action name of `Logger.capture` is not `{expected}`."),
                "Write the action name as the page name, `/`, and the name of the method.",
            ));
        }
    }
    diagnostics
}

/// The page name, `/`, and the name of the method that contains the call. The class of the method extends `PageContext`.
fn action_name(file: &TsFile, call: usize) -> Option<String> {
    let mut method = None;
    for ancestor in ancestors(file, call) {
        match &file.nodes[ancestor].kind {
            Kind::ClassMethod { name, .. } if method.is_none() => method = Some(*name),
            Kind::Class {
                name,
                extends: Some(BASE),
                ..
            } => {
                let method = method.filter(|method| !method.is_empty())?;
                let name = (*name)?;
                let name = name.strip_suffix(SUFFIX).unwrap_or(name);
                let mut chars = name.chars();
                let first = chars.next()?;
                let page: String = first.to_lowercase().chain(chars).collect();
                return Some(format!("{page}/{method}"));
            }
            Kind::Class { .. } => return None,
            _ => {}
        }
    }
    None
}

fn is_capture(file: &TsFile, callee: usize) -> bool {
    let Kind::Member {
        object,
        property: "capture",
    } = &file.nodes[without_parentheses(file, callee)].kind
    else {
        return false;
    };
    identifier_name(file, *object) == Some("Logger")
}

/// The nodes around the node at `index`: its parent first, the program last.
fn ancestors(file: &TsFile, index: NodeIndex) -> impl Iterator<Item = NodeIndex> {
    let parent = |child: NodeIndex| file.nodes.get(child)?.parent;
    iter::successors(parent(index), move |ancestor| parent(*ancestor))
}

/// The expression at `index`, without the parentheses around it.
fn without_parentheses(file: &TsFile, mut index: NodeIndex) -> NodeIndex {
    while let Kind::Parenthesized { inner } = file.nodes[index].kind {
        index = inner;
    }
    index
}

/// The name, when the expression at `index` is a name.
fn identifier_name<'a>(file: &TsFile<'a>, index: NodeIndex) -> Option<&'a str> {
    let Kind::Identifier { name, .. } = file.nodes[index].kind else {
        return None;
    };
    Some(name)
}
