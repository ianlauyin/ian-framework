use oxc_ast::ast::BindingIdentifier;
use oxc_ast::ast::Expression;
use oxc_ast::ast::VariableDeclarator;

/// A name of a top-level `const` with a value.
pub struct Const<'a> {
    pub exported: bool,
    pub declarator: &'a VariableDeclarator<'static>,
    pub id: &'a BindingIdentifier<'static>,
    pub value: &'a Expression<'static>,
}
