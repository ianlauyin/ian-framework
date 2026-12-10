use oxc_ast::Comment as AstComment;

use crate::file::ts::source::Source;

pub struct Comment<'a> {
    pub text: &'a str,
    pub line: u32,
    pub column: u32,
    pub is_line: bool,
}

impl<'a> Comment<'a> {
    pub(super) fn new(source: &Source<'a>, comment: &AstComment) -> Self {
        let (line, column) = source.position(comment.span.start);
        Self {
            text: comment.content_span().source_text(source.text),
            line,
            column,
            is_line: comment.is_line(),
        }
    }
}
