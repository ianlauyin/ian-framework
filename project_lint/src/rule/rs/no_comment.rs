// A comment is not permitted.
// Delete the comment, or write `// no-comment-ignore: <why> --<reason>`.
// Why a lint rule: Clippy has no rule that reads the text of a comment.

use std::path::Path;

use crate::diagnostic::Diagnostic;
use crate::file::rs::ParsedRustFile;
use crate::rule::no_comment::{RULE, violation};

/// A doc comment is a comment. A `no-comment-ignore` comment is a line comment that is not a doc comment.
pub fn diagnose(path: &Path, file: &ParsedRustFile) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for comment in &file.comments {
        if let Some((problem, fix)) = violation(&comment.text, comment.is_line && !comment.is_doc, "// {}") {
            diagnostics.push(Diagnostic::ian_project_lint(path, comment.line, comment.column, RULE, problem, fix));
        }
    }
    diagnostics
}

#[cfg(test)]
mod tests {
    use super::*;

    fn problems(source: &str) -> Vec<(u32, String)> {
        let file = ParsedRustFile::parse(source).expect("the source is parsed");
        diagnose(Path::new("api/src/a.rs"), &file).into_iter().map(|item| (item.line, item.problem)).collect()
    }

    #[test]
    fn a_permitted_comment_and_text_that_is_not_a_comment_pass() {
        let source = "\
// no-comment-ignore: PostgreSQL has a limit of 65,535 binds --external-fact
// TODO: remove after the migration
// ian-project-lint-ignore no-panic-prone-operations: the array has a fixed size
const URL: &str = \"https://example.com/a\"; // TODO: move to the config
const RAW: &str = r#\"a \" // b\"#;
const BYTES: &[u8] = br\"// c\";
fn run<'a>(text: &'a str) -> (&'a str, char, char, char) {
    (text, '/', '\\'', '\"')
}
";
        assert!(problems(source).is_empty());
    }

    #[test]
    fn each_other_comment_fails() {
        let source = "\
//! The module.
/// Runs.
fn run() {} // runs
/* a /* nested */ block */
/// no-comment-ignore: a doc comment --external-fact
// no-comment-ignore: a free reason --because
#[cfg(test)]
mod test {
    // in a test
}
";
        assert_eq!(
            problems(source),
            [
                (1, "A comment is not permitted.".to_owned()),
                (2, "A comment is not permitted.".to_owned()),
                (3, "A comment is not permitted.".to_owned()),
                (4, "A comment is not permitted.".to_owned()),
                (5, "A `no-comment-ignore` comment does not have the permitted form.".to_owned()),
                (6, "A `no-comment-ignore` comment has no text or no permitted reason.".to_owned()),
                (9, "A comment is not permitted.".to_owned()),
            ]
        );
    }
}
