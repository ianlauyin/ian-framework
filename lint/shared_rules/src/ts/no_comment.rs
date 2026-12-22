use std::path::Path;

use oxc_ast::Comment;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::lint::lint_ignore::{Form, LintIgnore};
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "no-comment",
    reason: Some("A comment that tells what the code does becomes false when the code changes."),
};

const PERMITTED_PREFIXES: [&str; 2] = ["TODO", "biome-ignore"];

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    if !path.starts_with("src") {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    let source = file.semantic.source_text();
    for comment in file.semantic.comments() {
        let (form, has_form) = if is_jsx_comment(source, comment) { (Form::Jsx, true) } else { (Form::Line, comment.is_line()) };
        if let Some((problem, fix)) = violation(file.text(&comment.content_span()), &PERMITTED_PREFIXES, form, has_form) {
            let (line, column) = file.position(comment.span.start);
            diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
        }
    }
    diagnostics
}

/// The problem and the fix of a comment that is not permitted.
///
/// `content` is the comment without its delimiters. `has_form` tells that the comment has the form `form`, which is the form that its place permits for an ignore comment.
pub fn violation(content: &str, permitted_prefixes: &[&str], form: Form, has_form: bool) -> Option<(&'static str, String)> {
    let text = content.trim_start_matches(|c: char| c == '*' || c == '/' || c == '!' || c.is_whitespace()).trim_end();
    if permitted_prefixes.iter().any(|prefix| text.starts_with(prefix)) {
        return None;
    }
    if let Some(lint_ignore) = text.strip_prefix(LintIgnore::MARKER) {
        return LintIgnore::parse(lint_ignore).violation(form, has_form);
    }
    let form = LintIgnore::form(form);
    let permitted_reasons = LintIgnore::REASONS.join("`, `");
    let fix = format!("Delete the comment. If the code cannot show a necessary fact, write `{form}`. `<reason>` is one of `{permitted_reasons}`.");
    Some(("A comment is not permitted.", fix))
}

/// `{/* text */}` in JSX.
fn is_jsx_comment(source: &str, comment: &Comment) -> bool {
    let before = source.get(..comment.span.start as usize).unwrap_or_default().trim_end();
    let after = source.get(comment.span.end as usize..).unwrap_or_default().trim_start();
    before.ends_with('{') && after.starts_with('}')
}
