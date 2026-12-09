use oxc_ast::Comment as AstComment;

use oxc_span::Span;

pub struct Comment<'a> {
    pub text: &'a str,
    pub span: Span,
    pub is_line: bool,
}

impl<'a> Comment<'a> {
    pub(super) fn new(source: &'a str, comment: &AstComment) -> Self {
        Self {
            span: comment.span,
            text: comment.content_span().source_text(source),
            is_line: comment.is_line(),
        }
    }
}
