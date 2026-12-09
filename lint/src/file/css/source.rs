use std::path::{Path, PathBuf};

use crate::file::css::parse::{Item, parse};

pub struct CssFile<'a> {
    pub path: &'a Path,
    pub source: &'a str,
    /// The comments, the declarations, the rules, and the at-rules at the top level, in the order of the source.
    pub items: Vec<Item>,
    pub(crate) srcs: &'a [PathBuf],
}

impl<'a> CssFile<'a> {
    /// Only the files of this folder use the parser: the rules read the result.
    pub fn parse(path: &'a Path, source: &'a str, srcs: &'a [PathBuf]) -> Self {
        Self {
            path,
            source,
            items: parse(source),
            srcs,
        }
    }
}
