use std::path::Path;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::css::CssFile;
use ian_lint_core::lint::lint_ignore::Form;

use crate::ts::no_comment::{RULE, violation};

const PERMITTED_PREFIXES: [&str; 3] = ["TODO", "stylelint-disable", "stylelint-enable"];

pub fn diagnose(path: &Path, file: &CssFile) -> Vec<Diagnostic> {
    if !path.starts_with("src") {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    for comment in &file.comments {
        if let Some((problem, fix)) = violation(&comment.text, &PERMITTED_PREFIXES, Form::Block, true) {
            diagnostics.push(Diagnostic::ian_lint(path, comment.line, comment.column, RULE, problem, fix));
        }
    }
    diagnostics
}
