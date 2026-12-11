//! Each `index.css` of a component has only one root selector.
//!
//! The root selector is the first selector at the top level of the file.
//! A top-level `@media`, `@supports`, `@container` or `@layer` block can contain the root selector again.
//!
//! The rule compares only the first simple selector and if the selector is only that: it accepts `.a > .c` after the root `.a > .b`.
//!
//! Why a lint rule: it is a structure of the CSS files.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::css::CssFile;
use crate::file::place::Place;
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "single-root-selector",
    reason: Some("A second root selector is not inside the component, so its styles can change tags of a different component."),
};

pub fn diagnose(path: &Path, file: &CssFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    let place = Place::new(path, srcs);
    if !path.ends_with("index.css") || !(place.in_folder("component") || place.in_folder("module")) {
        return diagnostics;
    }
    let Some(root) = file.selectors.first() else {
        return diagnostics;
    };
    for selector in file
        .selectors
        .iter()
        .filter(|selector| !selector.nested && (selector.head != root.head || selector.head_only != root.head_only))
    {
        let head = &root.head;
        let (problem, fix) = if selector.head == *head {
            (
                format!("A selector that starts with {head} is at the top level, not in the block of the root selector."),
                format!("Move the part after {head} into the block of {head}."),
            )
        } else {
            (
                format!("{} is a second root selector. The root selector of this file is {head}.", selector.head),
                format!("Nest it in {head}, or move its tag to a new component folder that has its own `index.css`."),
            )
        };
        diagnostics.push(Diagnostic::ian_lint(path, selector.line, selector.column, RULE, problem, fix));
    }
    diagnostics
}
