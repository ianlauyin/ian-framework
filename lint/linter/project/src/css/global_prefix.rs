use std::path::Path;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::css::CssFile;
use ian_lint_core::file::css::head::Head;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "global-prefix",
    reason: Some("The `g-` prefix keeps a common component class different from a page class."),
};

pub fn diagnose(path: &Path, file: &CssFile) -> Vec<Diagnostic> {
    if !path.ends_with("index.css") || !path.starts_with("src/component") {
        return Vec::new();
    }
    let Some(root) = file.root() else { return Vec::new() };
    if let Head::Class(name) = &root.head
        && name.starts_with("g-")
    {
        return Vec::new();
    }
    vec![Diagnostic::ian_lint(
        path,
        root.line,
        root.column,
        RULE,
        format!("The root selector is {}, not a `g-` class name.", root.head),
        "Give the root selector and the outermost tag in `index.tsx` a `g-` class name.".to_owned(),
    )]
}
