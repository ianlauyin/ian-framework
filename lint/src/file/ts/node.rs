use oxc_semantic::{AstNode, Semantic};
use oxc_span::{GetSpan as _, Span};

use crate::file::ts::kind::Kind;

/// The index of a node in `TsFile::nodes`.
pub type NodeIndex = usize;

pub struct Node<'a> {
    pub kind: Kind<'a>,
    pub span: Span,
    /// The index in `TsFile::nodes` of the node that this node is in. `None` for the program.
    pub parent: Option<NodeIndex>,
}

impl<'a> Node<'a> {
    pub(super) fn new(source: &'a str, semantic: &Semantic, node: &AstNode) -> Self {
        Self {
            kind: Kind::new(source, semantic, node),
            span: node.kind().span(),
            parent: (node.id().index() != 0).then(|| semantic.nodes().parent_id(node.id()).index()),
        }
    }
}
