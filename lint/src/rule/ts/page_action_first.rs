// `{page}.action` is not a constant at the top of a component.
// Declare `const pageAction = {page}.action;` as a statement of the component body, and use the constant.
// Why a lint rule: `action` reads the page from the context. An event handler runs with no owner, so the read throws there.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::place::in_tests;
use crate::file::ts::TsFile;
use crate::file::ts::kind::Kind;
use crate::file::ts::node::NodeIndex;
use crate::rule::Rule;
use std::iter;

pub const RULE: Rule = Rule {
    id: "page-action-first",
    reason: Some("`action` reads the page from the context. An event handler runs with no owner, so the read throws there."),
};

const PROPERTY: &str = "action";
const SUFFIX: &str = "Page";

pub fn diagnose(path: &Path, file: &TsFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    if in_tests(path, srcs) {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    for (member, node) in file.nodes.iter().enumerate() {
        let Kind::Member { object, property } = &node.kind else {
            continue;
        };
        if property != PROPERTY {
            continue;
        }
        let Some(page) = identifier_name(file, *object).filter(|name| name.ends_with(SUFFIX)) else {
            continue;
        };
        if is_component_constant(file, member) {
            continue;
        }
        diagnostics.push(Diagnostic::ian_lint(
            path,
            node.line,
            node.column,
            RULE,
            format!("`{page}.{PROPERTY}` is not a constant at the top of a component."),
            format!("Declare `const pageAction = {page}.{PROPERTY};` as a statement of the component body, and use the constant."),
        ));
    }
    diagnostics
}

/// The node at `member` is the full value of a `const` that is a direct statement of the body of a top-level function declaration.
fn is_component_constant(file: &TsFile, member: usize) -> bool {
    let mut ancestors = ancestors(file, member);
    let mut next = || ancestors.next().map(|ancestor| (ancestor, file.kind(ancestor)));
    if !matches!(next(), Some((_, Kind::Declarator { init: Some(init), .. })) if *init == member) {
        return false;
    }
    if !matches!(next(), Some((_, Kind::Variables { is_const: true, .. }))) {
        return false;
    }
    if !matches!(next(), Some((_, Kind::FunctionBody))) {
        return false;
    }
    if !matches!(next(), Some((_, Kind::Function(function))) if !function.is_arrow) {
        return false;
    }
    match next() {
        Some((0, _)) => true,
        Some((_, Kind::Export | Kind::ExportDefault)) => matches!(next(), Some((0, _))),
        _ => false,
    }
}

/// The nodes around the node at `index`: its parent first, the program last.
fn ancestors(file: &TsFile, index: NodeIndex) -> impl Iterator<Item = NodeIndex> {
    let parent = |child: NodeIndex| file.nodes.get(child)?.parent;
    iter::successors(parent(index), move |ancestor| parent(*ancestor))
}

/// The name, when the expression at `index` is a name.
fn identifier_name(file: &TsFile, index: NodeIndex) -> Option<&str> {
    let Kind::Identifier { name, .. } = file.kind(index) else {
        return None;
    };
    Some(name)
}
