// A top-level declaration is an arrow function.
// Write a `function` declaration.
// Why a lint rule: A `function` declaration is hoisted, so the private functions can be below the exported items.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::ts::ParsedTypeScriptFile;
use crate::file::ts::declared::DeclarationKind;
use crate::file::ts::function::Function;
use crate::file::ts::kind::TsNodeKind;
use crate::file::ts::node::NodeIndex;
use crate::file::ts::node::TsNode;
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "no-top-level-arrow",
    reason: Some("A `function` declaration is hoisted, so the private functions can be below the exported items."),
};

const FIX: &str = "Write a `function` declaration.";

const ALLOWED: [&str; 2] = ["initialState", "initialStore"];

pub fn diagnose(path: &Path, file: &ParsedTypeScriptFile, _srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for (statement, node) in children(file, 0) {
        if matches!(node.kind, TsNodeKind::ExportDefault) {
            let is_arrow = children(file, statement)
                .next()
                .is_some_and(|(_, value)| matches!(&value.kind, TsNodeKind::Function(function) if function.is_arrow));
            if is_arrow {
                diagnostics.push(Diagnostic::ian_project_lint(path, node.line, node.column, RULE, "The default export is an arrow function.", FIX));
            }
            continue;
        }
        let (variables, _) = declaration(file, statement);
        if !matches!(file.kind(variables), TsNodeKind::Variables { .. }) {
            continue;
        }
        for (_, declarator) in children(file, variables) {
            let TsNodeKind::Declarator { declared, init: Some(init), .. } = &declarator.kind else {
                continue;
            };
            if !function(file, *init).is_some_and(|function| function.is_arrow) {
                continue;
            }
            let name = if let DeclarationKind::Name(name) = declared { Some(name.text.as_str()) } else { None };
            if name.is_some_and(|name| ALLOWED.contains(&name)) {
                continue;
            }
            let name = name.map_or_else(|| "A top-level declaration".to_owned(), |name| format!("`{name}`"));
            diagnostics.push(Diagnostic::ian_project_lint(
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
fn children(file: &ParsedTypeScriptFile, index: NodeIndex) -> impl Iterator<Item = (NodeIndex, &TsNode)> {
    let descendants = file.nodes.iter().enumerate().skip(index + 1).take_while(move |(_, node)| node.parent >= Some(index));
    descendants.filter(move |(_, node)| node.parent == Some(index))
}

/// The expression at `index`, without the parentheses around it.
fn without_parentheses(file: &ParsedTypeScriptFile, mut index: NodeIndex) -> NodeIndex {
    while let TsNodeKind::Parenthesized { inner } = *file.kind(index) {
        index = inner;
    }
    index
}

/// The function that is the value of the expression at `index`. Parentheses around it are ignored.
fn function(file: &ParsedTypeScriptFile, index: NodeIndex) -> Option<&Function> {
    let TsNodeKind::Function(function) = file.kind(without_parentheses(file, index)) else {
        return None;
    };
    Some(function)
}

/// The declaration of the top-level statement at `index`, and if it is exported with `export`.
fn declaration(file: &ParsedTypeScriptFile, index: NodeIndex) -> (NodeIndex, bool) {
    if matches!(file.kind(index), TsNodeKind::Export)
        && let Some((declaration, _)) = children(file, index).next()
    {
        (declaration, true)
    } else {
        (index, false)
    }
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
    fn a_function_declaration_passes() {
        let source = "\
export function a(): void {}
function b(): void {
    const inner = () => 1;
    inner();
}
const list = [1].map(item => item);
const helper = function () {};
const options = {run: () => 1};
class C {
    run = () => {};
}
export default function () {}
const initialState = (): State => ({});
const initialStore = (): Store => ({});
";
        assert!(diagnostics(source).is_empty());
    }

    #[test]
    fn a_top_level_arrow_function_fails() {
        let source = "\
const a = () => 1;
export const b = async (): Promise<void> => {};
let c: Handler = (() => {}), d = 1;
export default () => 1;
";
        let found = diagnostics(source);
        let problems: Vec<_> = found.iter().map(|item| item.problem.as_str()).collect();
        assert_eq!(
            problems,
            [
                "`a` is an arrow function.",
                "`b` is an arrow function.",
                "`c` is an arrow function.",
                "The default export is an arrow function.",
            ]
        );
        let lines: Vec<_> = found.iter().map(|item| item.line).collect();
        assert_eq!(lines, [1, 2, 3, 4]);
        assert_eq!(found[0].rule.id, "no-top-level-arrow");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Write a `function` declaration.");
    }
}
