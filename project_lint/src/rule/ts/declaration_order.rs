// This item is out of declaration order.
// Put imports first, then private types and constants, then exported items, then private interfaces, then private functions.
// Why a lint rule: That order keeps the exported items in one place.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::place::in_tests;
use crate::file::ts::ParsedTypeScriptFile;
use crate::file::ts::kind::TsNodeKind;
use crate::file::ts::node::NodeIndex;
use crate::file::ts::node::TsNode;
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

pub fn diagnose(path: &Path, file: &ParsedTypeScriptFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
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
            diagnostics.push(Diagnostic::ian_project_lint(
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

const fn group(statement: &TsNodeKind) -> Option<u8> {
    if let TsNodeKind::Import { .. } | TsNodeKind::ImportEquals = statement {
        Some(IMPORT)
    } else if let TsNodeKind::Variables { .. } | TsNodeKind::TypeDeclaration { is_interface: false, .. } = statement {
        Some(PRIVATE_TYPE_OR_CONSTANT)
    } else if let TsNodeKind::Export | TsNodeKind::ExportDefault | TsNodeKind::ExportNames { .. } | TsNodeKind::ExportAll { .. } | TsNodeKind::ExportAssignment = statement {
        Some(EXPORT)
    } else if let TsNodeKind::TypeDeclaration { is_interface: true, .. } = statement {
        Some(PRIVATE_INTERFACE)
    } else if let TsNodeKind::Function(function) = statement
        && !function.is_arrow
    {
        Some(PRIVATE_FUNCTION)
    } else {
        None
    }
}

/// The nodes directly in the node at `index`, in the order of the source.
fn children(file: &ParsedTypeScriptFile, index: NodeIndex) -> impl Iterator<Item = (NodeIndex, &TsNode)> {
    let descendants = file.nodes.iter().enumerate().skip(index + 1).take_while(move |(_, node)| node.parent >= Some(index));
    descendants.filter(move |(_, node)| node.parent == Some(index))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostic::Diagnostic;
    use crate::rule::ts::tests::with_source;
    use std::path::Path;

    fn diagnostics(source: &str) -> Vec<Diagnostic> {
        with_source(Path::new("src/a.ts"), source, diagnose)
    }

    #[test]
    fn items_in_order_pass() {
        let source = "\
import { read } from \"pkg\";
import type { TsNodeKind } from \"pkg\";
type Local = string;
const value = 1;
let ready = false;
export const name = \"a\";
export type Public = string;
export function run(): void {}
interface Hidden {
  name: string;
}
function helper(): void {}
";
        assert!(diagnostics(source).is_empty());
    }

    #[test]
    fn an_item_out_of_order_fails() {
        let source = "\
import { read } from \"pkg\";
export const name = \"a\";
type Local = string;
const value = 1;
function helper(): void {}
interface Hidden {
  name: string;
}
";
        let found = diagnostics(source);
        let lines: Vec<_> = found.iter().map(|item| item.line).collect();
        assert_eq!(lines, vec![3, 4, 6]);
        assert_eq!(found[0].rule.id, "declaration-order");
        assert_eq!(found[0].problem, "This item is out of declaration order.");
        assert_eq!(
            found[0].fix.as_deref().unwrap_or_default(),
            "Put imports first, then private types and constants, then exported items, then private interfaces, then private functions."
        );
        assert!(found.iter().all(|item| item.problem == found[0].problem));
        assert!(found.iter().all(|item| item.fix.as_deref().unwrap_or_default() == found[0].fix.as_deref().unwrap_or_default()));
    }

    #[test]
    fn a_statement_with_no_group_passes_and_does_not_change_the_order() {
        let source = "\
import { read } from \"pkg\";
run();
const value = 1;
class Local {}
enum TsNodeKind {
  A,
}
export const name = \"a\";
register();
function helper(): void {}
";
        assert!(diagnostics(source).is_empty());
    }

    #[test]
    fn an_item_out_of_order_after_a_statement_with_no_group_fails() {
        let source = "\
export const name = \"a\";
run();
const value = 1;
";
        let found = diagnostics(source);
        let lines: Vec<_> = found.iter().map(|item| item.line).collect();
        assert_eq!(lines, vec![3]);
    }
}
