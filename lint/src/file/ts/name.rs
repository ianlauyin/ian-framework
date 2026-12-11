use oxc_ast::ast;

use crate::file::ts::source::Source;

#[derive(Clone)]
pub struct Name {
    pub text: String,
    pub line: u32,
    pub column: u32,
}

impl Name {
    pub(super) fn new(source: &Source<'_>, id: &ast::BindingIdentifier) -> Self {
        let (line, column) = source.position(id.span.start);
        Self {
            text: id.span.source_text(source.text).to_owned(),
            line,
            column,
        }
    }

    pub(super) fn from_pattern(source: &Source<'_>, pattern: &ast::BindingPattern) -> Option<Self> {
        let ast::BindingPattern::BindingIdentifier(id) = pattern else { return None };
        Some(Self::new(source, id))
    }
}
