use std::path::Path;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::rs::RsFile;
use ian_lint_core::lint::lint_ignore::Form;

use crate::ts::no_comment::{RULE, violation};

const PERMITTED_PREFIXES: [&str; 1] = ["TODO"];

/// A doc comment is a comment. An ignore comment is a line comment that is not a doc comment.
pub fn diagnose(path: &Path, file: &RsFile) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for comment in &file.comments {
        if let Some((problem, fix)) = violation(&comment.text, &PERMITTED_PREFIXES, Form::Line, comment.is_line && !comment.is_doc) {
            diagnostics.push(Diagnostic::ian_lint(path, comment.line, comment.column, RULE, problem, fix));
        }
    }
    diagnostics
}
