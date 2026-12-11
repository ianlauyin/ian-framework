use oxc_ast::Comment as AstComment;

use crate::file::ts::source::Source;

pub struct Comment {
    pub text: String,
    pub line: u32,
    pub column: u32,
    pub is_line: bool,
    /// `{/* text */}` in JSX.
    pub in_jsx_braces: bool,
}

impl Comment {
    pub(super) fn new(source: &Source<'_>, comment: &AstComment) -> Self {
        let (line, column) = source.position(comment.span.start);
        let before = source.text.get(..comment.span.start as usize).unwrap_or_default().trim_end();
        let after = source.text.get(comment.span.end as usize..).unwrap_or_default().trim_start();
        Self {
            text: comment.content_span().source_text(source.text).to_owned(),
            line,
            column,
            is_line: comment.is_line(),
            in_jsx_braces: before.ends_with('{') && after.starts_with('}'),
        }
    }
}
