// A comment is not permitted.
// Delete the comment, or write `/* no-comment-ignore: <why> --<reason> */`.
// Why a lint rule: Stylelint has no rule that reads the reason of a comment.

use std::path::Path;

use crate::diagnostic::Diagnostic;
use crate::file::css::CssFile;
use crate::rule::no_comment::{RULE, violation};

pub fn diagnose(path: &Path, file: &CssFile) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for comment in &file.comments {
        if let Some((problem, fix)) = violation(&comment.text, true, "/* {} */") {
            diagnostics.push(Diagnostic::ian_project_lint(path, comment.line, comment.column, RULE, problem, fix));
        }
    }
    diagnostics
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(source: &str) -> Vec<u32> {
        let file = CssFile::parse(source).expect("the source is parsed");
        diagnose(Path::new("web/src/style/a.css"), &file).iter().map(|item| item.line).collect()
    }

    #[test]
    fn a_permitted_comment_passes() {
        let source = "\
/* no-comment-ignore: Safari needs the prefix --external-fact */
/* stylelint-disable-next-line color-named -- the reason */
.a { content: \"/* text */\"; }
";
        assert!(lines(source).is_empty());
    }

    #[test]
    fn each_other_comment_fails() {
        let source = ".a {\n    /* the title */\n    color: #fff; /* no-comment-ignore: white */\n}\n";
        assert_eq!(lines(source), [2, 3]);
    }
}
