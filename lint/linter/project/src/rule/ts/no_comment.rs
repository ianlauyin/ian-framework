use std::path::Path;

use oxc_ast::Comment;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::lint::lint_ignore::Form;
use ian_lint_core::lint::lint_ignore::LintIgnore;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "no-comment",
    reason: Some("A comment that tells what the code does becomes false when the code changes."),
};

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    if !path.starts_with("src") {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    for comment in file.semantic.comments() {
        let text = file
            .text(&comment.content_span())
            .trim_start_matches(|c: char| matches!(c, '*' | '/' | '!') || c.is_whitespace())
            .trim_end();
        if text.starts_with("TODO") || text.starts_with("biome-ignore") {
            continue;
        }

        let (line, column) = file.position(comment.span.start);
        let is_jsx = is_jsx_comment(file, comment);
        let form = if is_jsx { Form::Jsx } else { Form::Line };
        if let Some(lint_ignore) = text.strip_prefix(LintIgnore::MARKER) {
            let has_form = is_jsx || comment.is_line();
            if let Some((problem, fix)) = LintIgnore::parse(lint_ignore).violation(form, has_form) {
                diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
            }
            continue;
        }
        let permitted_form = LintIgnore::form(form);
        let permitted_reasons = LintIgnore::REASONS.join("`, `");
        let problem = "A comment is not permitted.";
        let fix = format!("Delete the comment. If the code cannot show a necessary fact, write `{permitted_form}`. `<reason>` is one of `{permitted_reasons}`.");
        diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
    }
    diagnostics
}

/// `{/* text */}` in JSX.
fn is_jsx_comment(file: &TsFile, comment: &Comment) -> bool {
    let source = file.semantic.source_text();
    let before = source.get(..comment.span.start as usize).unwrap_or_default().trim_end();
    let after = source.get(comment.span.end as usize..).unwrap_or_default().trim_start();
    before.ends_with('{') && after.starts_with('}')
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use ian_lint_core::file::ts::TsFile;

    use super::is_jsx_comment;

    #[test]
    fn a_jsx_comment_is_alone_in_its_braces() {
        let source = "const a = <p>{/* b */}{ /* c */ }{d /* e */}</p>; /* f */";
        let file = TsFile::parse(Path::new("a.tsx"), source).unwrap();
        assert_eq!(
            file.semantic.comments().iter().map(|comment| is_jsx_comment(&file, comment)).collect::<Vec<_>>(),
            [true, true, false, false]
        );
    }
}
