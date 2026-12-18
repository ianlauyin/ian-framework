// A comment is not permitted.
// Delete the comment, or write `// no-comment-ignore: <why> --<reason>`.
// Why a lint rule: Biome has no rule that reads the text of a comment.

use std::path::Path;

use crate::diagnostic::Diagnostic;
use crate::file::ts::ParsedTypeScriptFile;
use crate::rule::no_comment::{RULE, violation};

/// Between JSX tags, where a line comment is not possible, a `no-comment-ignore` comment is `{/* ... */}`.
pub fn diagnose(path: &Path, file: &ParsedTypeScriptFile) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for comment in &file.comments {
        if let Some((problem, fix)) = violation(&comment.text, comment.is_line || comment.in_jsx_braces, "// {}") {
            diagnostics.push(Diagnostic::ian_project_lint(path, comment.line, comment.column, RULE, problem, fix));
        }
    }
    diagnostics
}

#[cfg(test)]
mod tests {
    use super::*;

    fn problems(source: &str) -> Vec<(u32, String)> {
        let file = ParsedTypeScriptFile::parse(Path::new("web/src/a.tsx"), source).expect("the source is parsed");
        diagnose(Path::new("web/src/a.tsx"), &file).into_iter().map(|item| (item.line, item.problem)).collect()
    }

    #[test]
    fn a_permitted_comment_passes() {
        let source = "\
// no-comment-ignore: the browser refuses a larger beacon --external-fact
// TODO: remove after the migration
// biome-ignore lint/suspicious/noExplicitAny: the type is not known
// ian-project-lint-ignore no-top-level-arrow: the reason
const a = \"// text\";
const b = <div>{/* no-comment-ignore: the tag stays for the layout --ui-behaviour */}</div>;
";
        assert!(problems(source).is_empty());
    }

    #[test]
    fn each_other_comment_fails() {
        let source = "\
// adds one
/** The count. */
/* no-comment-ignore: a block comment --external-fact */
// no-comment-ignore: --external-fact
// no-comment-ignore: a free reason --because
// no-comment-ignore: no reason
";
        assert_eq!(
            problems(source),
            [
                (1, "A comment is not permitted.".to_owned()),
                (2, "A comment is not permitted.".to_owned()),
                (3, "A `no-comment-ignore` comment does not have the permitted form.".to_owned()),
                (4, "A `no-comment-ignore` comment has no text or no permitted reason.".to_owned()),
                (5, "A `no-comment-ignore` comment has no text or no permitted reason.".to_owned()),
                (6, "A `no-comment-ignore` comment has no text or no permitted reason.".to_owned()),
            ]
        );
    }
}
