use oxc_ast::ast;

use crate::file::ts::source::Source;

#[derive(Clone, Copy)]
pub struct Name<'a> {
    pub text: &'a str,
    pub line: u32,
    pub column: u32,
}

impl<'a> Name<'a> {
    pub(super) fn new(source: &Source<'a>, id: &ast::BindingIdentifier) -> Self {
        let (line, column) = source.position(id.span.start);
        Self {
            text: id.span.source_text(source.text),
            line,
            column,
        }
    }

    pub(super) fn from_pattern(source: &Source<'a>, pattern: &ast::BindingPattern) -> Option<Self> {
        let ast::BindingPattern::BindingIdentifier(id) = pattern else {
            return None;
        };
        Some(Self::new(source, id))
    }
}
