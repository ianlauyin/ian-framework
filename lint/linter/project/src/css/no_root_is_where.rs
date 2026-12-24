use std::path::Path;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::css::CssFile;
use ian_lint_core::file::css::head::Head;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "no-root-is-where",
    reason: Some("The list in `:is()` or `:where()` hides a second root selector from `single-root-selector`."),
};

pub fn diagnose(path: &Path, file: &CssFile) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    if path == Path::new("src/index.css") {
        return diagnostics;
    }
    for selector in file.selectors.iter().filter(|selector| selector.depth == 0 && selector.head == Head::SelectorList) {
        let problem = "A top-level selector starts with `:is()` or `:where()`.";
        let fix = "Write one id, class name, tag or attribute as the root selector.";
        diagnostics.push(Diagnostic::ian_lint(path, selector.line, selector.column, RULE, problem, fix));
    }
    diagnostics
}
