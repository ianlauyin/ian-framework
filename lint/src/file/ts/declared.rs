use oxc_ast::ast;

use crate::file::ts::name::Name;
use crate::file::ts::source::Source;

pub enum Declared<'a> {
    Name(Name<'a>),
    /// `[a, , b]` gives `a`, `None` and `b`. An item that is not a plain name is `None`.
    Array(Vec<Option<&'a str>>),
    Other,
}

impl<'a> Declared<'a> {
    pub(super) fn new(source: &Source<'a>, pattern: &ast::BindingPattern) -> Self {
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
