pub mod comment;
pub mod declared;
pub mod function;
pub mod kind;
pub mod name;
pub mod node;
mod source;

use std::path::Path;

use oxc_allocator::Allocator;
use oxc_parser::Parser;
use oxc_semantic::SemanticBuilder;
use oxc_span::SourceType;

use crate::file::ts::comment::Comment;
use crate::file::ts::node::Node;
use crate::file::ts::source::Source;

pub struct TsFile<'a> {
    pub comments: Vec<Comment<'a>>,
    /// All nodes of the tree, in the order of the source: a node is before the nodes in it. The first node is the
    /// program. A rule for one kind of node loops over them.
    pub nodes: Vec<Node<'a>>,
}

impl<'a> TsFile<'a> {
    /// Only the files of this folder use the parser: the rules read the result.
    /// The error starts with the line and the column.
    pub fn parse(path: &Path, source: &'a str) -> Result<Self, String> {
        let source_type = SourceType::from_path(path)
            .map_err(|error| format!(" The file is not TypeScript: {error}"))?;
        let allocator = Allocator::default();
        let parsed = Parser::new(&allocator, source, source_type).parse();
        let source = Source::new(source);
        if let Some(error) = parsed.diagnostics.errors().next() {
            let offset = error.labels.first().map_or(0, |label| label.offset());
            let (line, column) = source.position(offset);
            return Err(format!("{line}:{column}: The file does not parse: {error}"));
        }
        let semantic = SemanticBuilder::new()
            .with_build_nodes(true)
            .build(&parsed.program)
            .semantic;
        let comments = semantic
            .comments()
            .iter()
            .map(|comment| Comment::new(&source, comment))
            .collect();
        let nodes = semantic
            .nodes()
            .iter()
            .map(|node| Node::new(&source, &semantic, node))
            .collect();
        Ok(Self { comments, nodes })
    }
}
