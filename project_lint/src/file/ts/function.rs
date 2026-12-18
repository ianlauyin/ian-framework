use oxc_ast::ast;
use oxc_span::GetSpan as _;

use crate::file::ts::name::Name;
use crate::file::ts::node::NodeIndex;
use crate::file::ts::source::Source;

pub struct Function {
    pub name: Option<Name>,
    pub text: String,
    /// The source text of each parameter, without its type: `props`, `{ id, name }`.
    pub params: Vec<String>,
    pub is_arrow: bool,
    pub declare: bool,
    /// The type in `function f(): Type {}`.
    pub return_type: Option<NodeIndex>,
}

impl Function {
    pub(super) fn new(source: &Source<'_>, function: &ast::Function) -> Self {
        Self {
            name: function.id.as_ref().map(|id| Name::new(source, id)),
            text: function.span.source_text(source.text).to_owned(),
            params: function.params.items.iter().map(|param| param.pattern.span().source_text(source.text).to_owned()).collect(),
            is_arrow: false,
            declare: function.declare,
            return_type: function.return_type.as_ref().map(|annotation| annotation.type_annotation.node_id().index()),
        }
    }

    pub(super) fn arrow(source: &Source<'_>, arrow: &ast::ArrowFunctionExpression) -> Self {
        Self {
            name: None,
            text: arrow.span.source_text(source.text).to_owned(),
            params: arrow.params.items.iter().map(|param| param.pattern.span().source_text(source.text).to_owned()).collect(),
            is_arrow: true,
            declare: false,
            return_type: arrow.return_type.as_ref().map(|annotation| annotation.type_annotation.node_id().index()),
        }
    }
}
