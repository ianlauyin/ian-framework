pub(crate) mod item;
pub(crate) mod macro_body;

use proc_macro2::Span;

pub struct RsFile {
    pub ast: syn::File,
}

impl RsFile {
    /// The error starts with the line and the column.
    pub fn parse(source: &str) -> Result<Self, String> {
        let ast = syn::parse_file(source).map_err(|error| {
            let (line, column) = position(error.span());
            format!("{line}:{column}: The file does not parse: {error}")
        })?;
        Ok(Self { ast })
    }
}

/// The line and the column of the start of `span`, from 1. The column counts characters.
pub fn position(span: Span) -> (u32, u32) {
    let start = span.start();
    (start.line as u32, start.column as u32 + 1)
}
