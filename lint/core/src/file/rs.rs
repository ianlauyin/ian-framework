pub mod comment;
pub mod test_item;

use crate::file::rs::comment::Comment;
use crate::file::rs::test_item::{TestModule, extract_tests};

pub struct RsFile {
    pub ast: syn::File,
    pub comments: Vec<Comment>,
    pub test_modules: Vec<TestModule>,
}

impl RsFile {
    pub fn parse(source: &str) -> Result<Self, String> {
        let mut ast = syn::parse_file(source).map_err(|error| {
            let start = error.span().start();
            format!("{}:{}: The file does not parse: {error}", start.line, start.column + 1)
        })?;
        let test_modules = extract_tests(&mut ast.items);
        Ok(Self {
            ast,
            comments: comment::comments(source),
            test_modules,
        })
    }
}
