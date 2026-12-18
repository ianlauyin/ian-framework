use oxc_ast::ast;

use crate::file::ts::name::Name;
use crate::file::ts::source::Source;

pub enum DeclarationKind {
    Name(Name),
    /// `[a, , b]` gives `a`, `None` and `b`. An item that is not a plain name is `None`.
    Array(Vec<Option<String>>),
    Other,
}

impl DeclarationKind {
    pub(super) fn new(source: &Source<'_>, pattern: &ast::BindingPattern) -> Self {
        if let Some(name) = Name::from_pattern(source, pattern) {
            Self::Name(name)
        } else if let ast::BindingPattern::ArrayPattern(array) = pattern {
            let names = array.elements.iter().map(|element| {
                let name = Name::from_pattern(source, element.as_binding_pattern()?)?;
                Some(name.text)
            });
            Self::Array(names.collect())
        } else {
            Self::Other
        }
    }
}
