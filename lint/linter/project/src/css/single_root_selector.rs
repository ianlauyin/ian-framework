use std::path::Path;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::css::CssFile;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "single-root-selector",
    reason: Some("A second root selector can style the tags of a different component."),
};

pub fn diagnose(path: &Path, file: &CssFile) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    let is_checked = path.starts_with("src/page") || (path.ends_with("index.css") && (path.starts_with("src/component") || path.starts_with("src/module")));
    if !is_checked {
        return diagnostics;
    }
    let Some(root) = file.root() else {
        return diagnostics;
    };
    for selector in file.selectors.iter().filter(|selector| selector.depth == 0 && *selector != root) {
        let (problem, fix) = if selector.head == root.head {
            (
                format!("This selector starts with {}, but it is not in the root block.", root.head),
                format!("Move it into the {} block. Put an at-rule such as `@media` in that block too.", root.head),
            )
        } else {
            (
                format!("{} is a second root selector.", selector.head),
                format!("Nest it in {}, or move its tag to a new component.", root.head),
            )
        };
        diagnostics.push(Diagnostic::ian_lint(path, selector.line, selector.column, RULE, problem, fix));
    }
    diagnostics
}
