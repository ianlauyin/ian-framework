use std::path::Path;

use oxc_ast::ast::Statement;
use oxc_span::GetSpan as _;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "declaration-order",
    reason: Some("That order keeps the exported items in one place."),
};

const IMPORT: u8 = 0;
const PRIVATE_TYPE_OR_CONSTANT: u8 = 1;
const EXPORT: u8 = 2;
const PRIVATE_INTERFACE: u8 = 3;
const PRIVATE_FUNCTION: u8 = 4;

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    if !path.starts_with("src") {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    let mut last: Option<u8> = None;
    for statement in &file.semantic.nodes().program().body {
        let Some(group) = group(statement) else { continue };
        if last.is_some_and(|previous| group < previous) {
            let (line, column) = file.position(statement.span().start);
            let problem = "This item is out of declaration order.";
            let fix = "Put imports first, then private types and constants, then exported items, then private interfaces, then private functions.";
            diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
        }
        last = Some(last.map_or(group, |previous| previous.max(group)));
    }
    diagnostics
}

/// `None` for a statement that can be at each place, such as a call, a class, or an enum.
const fn group(statement: &Statement) -> Option<u8> {
    if matches!(statement, Statement::ImportDeclaration(_) | Statement::TSImportEqualsDeclaration(_)) {
        Some(IMPORT)
    } else if matches!(statement, Statement::VariableDeclaration(_) | Statement::TSTypeAliasDeclaration(_)) {
        Some(PRIVATE_TYPE_OR_CONSTANT)
    } else if matches!(
        statement,
        Statement::ExportDeclaration(_)
            | Statement::ExportDefaultDeclaration(_)
            | Statement::ExportNamedDeclaration(_)
            | Statement::ExportFromDeclaration(_)
            | Statement::ExportAllDeclaration(_)
            | Statement::TSExportAssignment(_)
            | Statement::TSNamespaceExportDeclaration(_)
    ) {
        Some(EXPORT)
    } else if matches!(statement, Statement::TSInterfaceDeclaration(_)) {
        Some(PRIVATE_INTERFACE)
    } else if matches!(statement, Statement::FunctionDeclaration(_)) {
        Some(PRIVATE_FUNCTION)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use ian_lint_core::diagnostic::Diagnostic;

    use super::diagnose;
    use crate::ts::tests::with_source;

    fn diagnostics(source: &str) -> Vec<Diagnostic> {
        with_source(Path::new("src/a.ts"), source, diagnose)
    }

    #[test]
    fn items_in_order_pass() {
        let source = "\
import { read } from \"pkg\";
import type { Kind } from \"pkg\";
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
enum Kind {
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

    #[test]
    fn the_error_is_at_the_start_of_the_statement() {
        let found = diagnostics("export const name = \"a\";\n  const value = 1;\n");
        assert_eq!(found.len(), 1);
        assert_eq!((found[0].line, found[0].column), (2, 3));
    }

    #[test]
    fn a_file_outside_src_is_not_checked() {
        let source = "export const name = \"a\";\nconst value = 1;\n";
        for path in ["tests/a.test.ts", "vite.config.ts"] {
            assert!(with_source(Path::new(path), source, diagnose).is_empty());
        }
    }
}
