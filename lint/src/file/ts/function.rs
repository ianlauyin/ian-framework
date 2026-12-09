use oxc_ast::ast;
use oxc_span::GetSpan as _;

use crate::file::ts::name::Name;
use crate::file::ts::node::NodeIndex;

pub struct Function<'a> {
    pub name: Option<Name<'a>>,
    /// The source text of each parameter, without its type: `props`, `{ id, name }`.
    pub params: Vec<&'a str>,
    pub is_arrow: bool,
    pub declare: bool,
    /// The type in `function f(): Type {}`.
    pub return_type: Option<NodeIndex>,
}

impl<'a> Function<'a> {
    pub(super) fn new(source: &'a str, function: &ast::Function) -> Self {
        Self {
            name: function.id.as_ref().map(|id| Name::new(source, id)),
            params: function
                .params
                .items
                .iter()
                .map(|param| param.pattern.span().source_text(source))
                .collect(),
            is_arrow: false,
            declare: function.declare,
            return_type: function
                .return_type
                .as_ref()
                .map(|annotation| annotation.type_annotation.node_id().index()),
        }
    }

    pub(super) fn arrow(source: &'a str, arrow: &ast::ArrowFunctionExpression) -> Self {
        Self {
            name: None,
            params: arrow
                .params
                .items
                .iter()
                .map(|param| param.pattern.span().source_text(source))
                .collect(),
            is_arrow: true,
            declare: false,
            return_type: arrow
                .return_type
                .as_ref()
                .map(|annotation| annotation.type_annotation.node_id().index()),
        }
    }
}
