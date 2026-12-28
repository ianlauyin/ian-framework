use std::path::Path;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::rs::RsFile;
use ian_lint_core::lint::lint_ignore::Form;
use ian_lint_core::lint::lint_ignore::LintIgnore;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "no-comment",
    reason: Some("A comment that tells what the code does becomes false when the code changes."),
};

/// A doc comment is a comment. An ignore comment is a line comment that is not a doc comment.
pub fn diagnose(path: &Path, file: &RsFile) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for comment in &file.comments {
        let text = comment.text.trim_start_matches(|c: char| c == '*' || c == '/' || c == '!' || c.is_whitespace()).trim_end();
        if text.starts_with("TODO") {
            continue;
        }
        let violation = if let Some(lint_ignore) = text.strip_prefix(LintIgnore::MARKER) {
            LintIgnore::parse(lint_ignore).violation(Form::Line, comment.is_line && !comment.is_doc)
        } else {
            let form = LintIgnore::form(Form::Line);
            let permitted_reasons = LintIgnore::REASONS.join("`, `");
            let fix = format!("Delete the comment. If the code cannot show a necessary fact, write `{form}`. `<reason>` is one of `{permitted_reasons}`.");
            Some(("A comment is not permitted.", fix))
        };
        if let Some((problem, fix)) = violation {
            diagnostics.push(Diagnostic::ian_lint(path, comment.line, comment.column, RULE, problem, fix));
        }
    }
    diagnostics
}
