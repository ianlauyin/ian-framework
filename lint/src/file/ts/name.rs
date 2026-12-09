use oxc_ast::ast;
use oxc_span::Span;

#[derive(Clone, Copy)]
pub struct Name<'a> {
    pub text: &'a str,
    pub span: Span,
}

impl<'a> Name<'a> {
    pub(super) fn new(source: &'a str, id: &ast::BindingIdentifier) -> Self {
        Self {
            text: id.span.source_text(source),
            span: id.span,
        }
    }

    pub(super) fn from_pattern(source: &'a str, pattern: &ast::BindingPattern) -> Option<Self> {
        let ast::BindingPattern::BindingIdentifier(id) = pattern else {
            return None;
        };
        Some(Self::new(source, id))
    }
}
