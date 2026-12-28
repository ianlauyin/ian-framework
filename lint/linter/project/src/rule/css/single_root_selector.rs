use std::path::Path;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::css::CssFile;
use ian_lint_core::file::css::head::Head;
use ian_lint_core::lint::rule::Rule;

use crate::file::css::CssFileExt as _;

pub const RULE: Rule = Rule {
    id: "single-root-selector",
    reason: Some("A second root selector can style the tags of a different component."),
};

pub fn diagnose(path: &Path, file: &CssFile) -> Vec<Diagnostic> {
    if path == Path::new("src/index.css") {
        return Vec::new();
    }
    let Some(root) = file.root() else { return Vec::new() };
    let mut diagnostics = Vec::new();
    for selector in file.selectors.iter().filter(|selector| selector.depth == 0) {
        let (problem, fix) = if selector.head == Head::SelectorList {
            // The list can hide a second root selector.
            (
                "A top-level selector starts with `:is()` or `:where()`.".to_owned(),
                "Write one id, class name, tag or attribute as the root selector.".to_owned(),
            )
        } else if selector == root {
            continue;
        } else if selector.head == root.head {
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
