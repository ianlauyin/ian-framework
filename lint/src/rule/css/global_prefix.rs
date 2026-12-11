use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::css::CssFile;
use crate::file::css::head::Head;
use crate::file::place::Place;
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "global-prefix",
    reason: Some("A common component class without the `g-` prefix can have the name of a page class."),
};

pub fn diagnose(path: &Path, file: &CssFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    if !path.ends_with("index.css") || !Place::new(path, srcs).in_folder("component") {
        return Vec::new();
    }
    let Some(root) = file.selectors.first() else { return Vec::new() };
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
        format!("The root selector is {}, not a `g-` class name. All components in `src/component` have this prefix.", root.head),
        "Use a class name with the `g-` prefix as the root selector in this file and on the outermost tag in `index.tsx`.".to_owned(),
    )]
}
