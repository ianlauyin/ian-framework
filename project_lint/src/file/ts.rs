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
use crate::file::ts::kind::TsNodeKind;
use crate::file::ts::node::{NodeIndex, TsNode};
use crate::file::ts::source::Source;

pub struct ParsedTypeScriptFile {
    pub comments: Vec<Comment>,
    /// All nodes of the tree, in the order of the source: a node is before the nodes in it. The first node is the
    /// program. A rule for one kind of node loops over them.
    pub nodes: Vec<TsNode>,
}

impl ParsedTypeScriptFile {
    pub fn parse(path: &Path, source: &str) -> Result<Self, String> {
        let source_type = SourceType::from_path(path).map_err(|error| error.to_string())?;
        let allocator = Allocator::default();
        let parsed = Parser::new(&allocator, source, source_type).parse();
        if parsed.fatal_error {
            return Err("The parser cannot read this file.".to_owned());
        }
        let semantic = SemanticBuilder::new().with_build_nodes(true).build(&parsed.program).semantic;
        let source = Source::new(source);
        let comments = semantic.comments().iter().map(|comment| Comment::new(&source, comment)).collect();
        let nodes = semantic.nodes().iter().map(|node| TsNode::new(&source, &semantic, node)).collect();
        Ok(Self { comments, nodes })
    }

    /// The kind of the node at `index`. `TsNodeKind::Other` for an index that is not in the file.
    pub fn kind(&self, index: NodeIndex) -> &TsNodeKind {
        self.nodes.get(index).map_or(&TsNodeKind::Other, |node| &node.kind)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    use crate::file::ts::declared::DeclarationKind;
    use crate::file::ts::kind::TsNodeKind;

    #[test]
    fn array_declaration_keeps_the_position_of_each_name() {
        let file = ParsedTypeScriptFile::parse(Path::new("example.ts"), "const [first, , { nested }, last] = values;").expect("the source is parsed");
        let names = file.nodes.iter().find_map(|node| {
            if let TsNodeKind::Declarator {
                declared: DeclarationKind::Array(names),
                ..
            } = &node.kind
            {
                Some(names.iter().map(Option::as_deref).collect::<Vec<_>>())
            } else {
                None
            }
        });

        assert_eq!(names, Some(vec![Some("first"), None, None, Some("last")]));
    }
}
