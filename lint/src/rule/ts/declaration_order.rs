// This item is out of declaration order.
// Put imports first, then private types and constants, then exported items, then private interfaces, then private functions.
// Why a lint rule: That order keeps the exported items in one place.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::place::in_tests;
use crate::file::ts::TsFile;
use crate::file::ts::kind::Kind;
use crate::file::ts::node::Node;
use crate::file::ts::node::NodeIndex;
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "declaration-order",
    reason: Some("That order keeps the exported items in one place."),
};

const IMPORT: u8 = 0;
const PRIVATE_TYPE_OR_CONSTANT: u8 = 1;
const EXPORT: u8 = 2;
const PRIVATE_INTERFACE: u8 = 3;
const PRIVATE_FUNCTION: u8 = 4;

pub fn diagnose(path: &Path, file: &TsFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    if in_tests(path, srcs) {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    let mut last: Option<u8> = None;
    for (_, statement) in children(file, 0) {
        let Some(group) = group(&statement.kind) else {
            continue;
        };
        if last.is_some_and(|previous| group < previous) {
            diagnostics.push(Diagnostic::ian_lint(
                path,
                statement.line,
                statement.column,
                RULE,
                "This item is out of declaration order.",
                "Put imports first, then private types and constants, then exported items, then private interfaces, then private functions.",
            ));
        }
        last = Some(last.map_or(group, |previous| previous.max(group)));
    }
    diagnostics
}

const fn group(statement: &Kind) -> Option<u8> {
    if let Kind::Import { .. } | Kind::ImportEquals = statement {
        Some(IMPORT)
    } else if let Kind::Variables { .. } | Kind::TypeDeclaration { is_interface: false, .. } = statement {
        Some(PRIVATE_TYPE_OR_CONSTANT)
    } else if let Kind::Export | Kind::ExportDefault | Kind::ExportNames { .. } | Kind::ExportAll { .. } | Kind::ExportAssignment = statement {
        Some(EXPORT)
    } else if let Kind::TypeDeclaration { is_interface: true, .. } = statement {
        Some(PRIVATE_INTERFACE)
    } else if let Kind::Function(function) = statement
        && !function.is_arrow
    {
        Some(PRIVATE_FUNCTION)
    } else {
        None
    }
}

/// The nodes directly in the node at `index`, in the order of the source.
fn children(file: &TsFile, index: NodeIndex) -> impl Iterator<Item = (NodeIndex, &Node)> {
    let descendants = file.nodes.iter().enumerate().skip(index + 1).take_while(move |(_, node)| node.parent >= Some(index));
    descendants.filter(move |(_, node)| node.parent == Some(index))
}
