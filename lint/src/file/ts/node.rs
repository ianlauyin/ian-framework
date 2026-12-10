use oxc_semantic::{AstNode, Semantic};
use oxc_span::{GetSpan as _, Span};

use crate::file::ts::kind::Kind;
use crate::file::ts::source::Source;

/// The index of a node in `TsFile::nodes`.
pub type NodeIndex = usize;

pub struct Node<'a> {
    pub kind: Kind<'a>,
    pub span: Span,
    pub line: u32,
    pub column: u32,
    /// The index in `TsFile::nodes` of the node that this node is in. `None` for the program.
    pub parent: Option<NodeIndex>,
}

impl<'a> Node<'a> {
    pub(super) fn new(source: &Source<'a>, semantic: &Semantic, node: &AstNode) -> Self {
        let span = node.kind().span();
        let (line, column) = source.position(span.start);
        Self {
            kind: Kind::new(source, semantic, node),
            span,
            line,
            column,
            parent: (node.id().index() != 0).then(|| semantic.nodes().parent_id(node.id()).index()),
        }
    }
}
