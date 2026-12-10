pub mod parse;
pub(crate) mod position;
pub(crate) mod scan;
pub(crate) mod selector;
pub(crate) mod sheet;

use crate::file::css::parse::{Item, parse};

pub struct CssFile<'a> {
    pub source: &'a str,
    /// The comments, the declarations, the rules, and the at-rules at the top level, in the order of the source.
    pub items: Vec<Item>,
}

impl<'a> CssFile<'a> {
    /// Only the files of this folder use the parser: the rules read the result.
    pub fn parse(source: &'a str) -> Self {
        Self {
            source,
            items: parse(source),
        }
    }

    /// The line and the column of `offset`, from 1. The column counts characters.
    pub fn position(&self, offset: u32) -> (u32, u32) {
        let before = &self.source[..self.source.floor_char_boundary(offset as usize)];
        let line = before.matches('\n').count() as u32 + 1;
        let column = before.rsplit('\n').next().unwrap_or("").chars().count() as u32 + 1;
        (line, column)
    }
}
