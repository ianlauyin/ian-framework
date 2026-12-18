use oxc_ast::{AstKind, ast};
use oxc_semantic::{AstNode, Semantic};
use oxc_span::GetSpan as _;

use crate::file::ts::declared::DeclarationKind;
use crate::file::ts::function::Function;
use crate::file::ts::name::Name;
use crate::file::ts::node::NodeIndex;
use crate::file::ts::source::Source;

/// `Name = "value"` in an enum.
pub struct EnumMember {
    /// The value, when it is a string literal.
    pub value: Option<String>,
    pub line: u32,
    pub column: u32,
}

impl EnumMember {
    fn new(source: &Source<'_>, member: &ast::TSEnumMember) -> Self {
        let (line, column) = source.position(member.span.start);
        let value = if let Some(ast::Expression::StringLiteral(literal)) = &member.initializer {
            Some(literal.span.shrink(1).source_text(source.text).to_owned())
        } else {
            None
        };
        Self { value, line, column }
    }
}

pub enum TsNodeKind {
    Import {
        from: String,
        is_type: bool,
    },
    /// `X` in `import X from "./x";`.
    ImportDefault {
        name: String,
    },
    /// `x as y` in `import {x as y} from "./x";`. Without `as`, `imported` and `local` are the same.
    ImportName {
        imported: String,
        local: String,
        is_type: bool,
    },
    /// `* as x` in `import * as x from "./x";`.
    ImportNamespace,
    /// `import x = require("./x");`.
    ImportEquals,
    /// `import("./x")`.
    DynamicImport {
        source: NodeIndex,
    },
    /// `export class X {}`, `export const x = 1;`. The declaration is its child.
    Export,
    /// `export default ...;`. The declaration or the expression is its child.
    ExportDefault,
    /// `x` in `export {x};` and in `export {x} from "./x";`. `name` is `x` in `export {x};`.
    ExportName {
        name: Option<String>,
        is_type: bool,
    },
    /// `export {x};` and `export {x} from "./x";`. Its children are the names.
    ExportNames {
        from: Option<String>,
        is_type: bool,
    },
    /// `export * from "./x";`.
    ExportAll {
        from: String,
        is_type: bool,
    },
    /// `export = x;` and `export as namespace X;`.
    ExportAssignment,
    Class {
        name: Option<String>,
        /// The base class, when it is a plain name.
        extends: Option<String>,
        has_extends: bool,
        /// `State` in `extends Base<State>`.
        extends_types: Vec<NodeIndex>,
    },
    ClassBody,
    ClassMethod {
        /// Empty for a computed name and for a `#` name.
        name: String,
        /// `x` for the name `#x`.
        hash_name: Option<String>,
        is_static: bool,
        is_private: bool,
        is_constructor: bool,
        is_override: bool,
        decorators: Vec<String>,
    },
    ClassProperty {
        name: String,
        is_static: bool,
        is_private: bool,
        value: Option<NodeIndex>,
    },
    Function(Function),
    Params,
    Param {
        /// Empty when it is not a plain name: `{ id, name }`, `[x, y]`.
        name: String,
        type_annotation: Option<NodeIndex>,
    },
    FunctionBody,
    /// `const a = 1, b = 2;`. Its children are the declarators.
    Variables {
        is_const: bool,
        is_declare: bool,
    },
    /// `a = 1` in `const a = 1;`.
    Declarator {
        declared: DeclarationKind,
        /// The type in `const a: Type = 1;`.
        type_annotation: Option<NodeIndex>,
        init: Option<NodeIndex>,
    },
    /// `expression;`.
    ExpressionStatement {
        expression: NodeIndex,
    },
    Enum {
        name: String,
        members: Vec<EnumMember>,
    },
    /// A type alias or an interface.
    TypeDeclaration {
        name: String,
        is_interface: bool,
        /// The line and the column of the first type after `extends` of an interface.
        extends: Option<(u32, u32)>,
    },
    /// `declare module "x" {}`. Its children are the name and the block.
    ModuleDeclaration {
        name: String,
        is_declare: bool,
    },
    /// The block of a module declaration. Its children are the statements.
    ModuleBlock,
    /// The type `object`.
    ObjectKeyword,
    /// `name: Type` in an interface or a type.
    PropertySignature {
        name: Option<String>,
        type_annotation: Option<NodeIndex>,
    },
    /// `Type` or `JSX.Element`, without the type arguments.
    TypeReference {
        name: String,
    },
    /// `A | B`. Its children are the types.
    TypeUnion,
    /// `A[]`. Its child is the type.
    TypeArray,

    /// A name that the code reads or writes.
    Identifier {
        name: String,
        /// The node that declares the name, when the file declares it.
        declaration: Option<NodeIndex>,
    },
    /// `object.property`.
    Member {
        object: NodeIndex,
        property: String,
    },
    /// `import.meta`.
    ImportMeta,
    Call {
        callee: NodeIndex,
        arguments: Vec<NodeIndex>,
    },
    New {
        callee: NodeIndex,
        arguments: Vec<NodeIndex>,
    },
    /// `left / right`. The operator is the text: `/`, `*`.
    Binary {
        operator: &'static str,
        left: NodeIndex,
        right: NodeIndex,
    },
    /// `left && right`. The operator is the text: `&&`, `||`, `??`.
    Logical {
        operator: &'static str,
        left: NodeIndex,
        right: NodeIndex,
    },
    /// `!argument`. The operator is the text: `!`, `-`, `typeof`.
    Unary {
        operator: &'static str,
        argument: NodeIndex,
    },
    /// `test ? consequent : alternate`.
    Conditional {
        test: NodeIndex,
        consequent: NodeIndex,
        alternate: NodeIndex,
    },
    If {
        consequent: NodeIndex,
        alternate: Option<NodeIndex>,
    },
    /// `(inner)`.
    Parenthesized {
        inner: NodeIndex,
    },
    /// `inner as Type`, `inner satisfies Type`, `inner!` and `inner<Type>`.
    TypeCast {
        inner: NodeIndex,
    },
    /// `<Type>inner`.
    TypeAssertion {
        inner: NodeIndex,
    },
    /// `{a: 1, b() {}}`. Its children are the properties.
    Object,
    ObjectProperty {
        /// `b() {}`.
        is_method: bool,
        value: NodeIndex,
    },
    Number(f64),
    String {
        value: String,
    },
    /// A text part of a template literal.
    TemplateText {
        raw: String,
    },
    Null,
    Boolean,

    JsxElement {
        /// The name of a component tag: `Show` in `<Show>`. `None` for `<div>` and `<A.B>`.
        tag: Option<String>,
        opening: NodeIndex,
        children: Vec<NodeIndex>,
    },
    JsxFragment,
    /// `<div id="x">`. Its children are the attributes.
    JsxOpening,
    JsxAttribute {
        /// Empty for a name with a namespace.
        name: String,
        value: Option<NodeIndex>,
    },
    /// `{expression}`.
    JsxExpression {
        expression: Option<NodeIndex>,
    },

    /// A node that no rule reads.
    Other,
}

impl TsNodeKind {
    #[allow(clippy::too_many_lines, reason = "The function has one branch for each kind of parser node.")]
    pub(super) fn new(source: &Source<'_>, semantic: &Semantic, node: &AstNode) -> Self {
        let ast_kind = node.kind();

        if let AstKind::ImportDeclaration(import) = ast_kind {
            Self::import(source, import)
        } else if let AstKind::ImportDefaultSpecifier(specifier) = ast_kind {
            Self::import_default(source, specifier)
        } else if let AstKind::ImportSpecifier(specifier) = ast_kind {
            Self::import_name(source, specifier)
        } else if let AstKind::ImportNamespaceSpecifier(_) = ast_kind {
            Self::ImportNamespace
        } else if let AstKind::TSImportEqualsDeclaration(_) = ast_kind {
            Self::ImportEquals
        } else if let AstKind::ImportExpression(import) = ast_kind {
            Self::DynamicImport {
                source: import.source.node_id().index(),
            }
        } else if let AstKind::ExportDeclaration(_) = ast_kind {
            Self::Export
        } else if let AstKind::ExportDefaultDeclaration(_) = ast_kind {
            Self::ExportDefault
        } else if let AstKind::ExportSpecifier(specifier) = ast_kind {
            let parent = semantic.nodes().parent_kind(node.id());
            Self::export_name(source, specifier, parent)
        } else if let AstKind::ExportNamedDeclaration(export) = ast_kind {
            Self::ExportNames {
                from: None,
                is_type: export.export_kind == ast::ImportOrExportKind::Type,
            }
        } else if let AstKind::ExportFromDeclaration(export) = ast_kind {
            Self::ExportNames {
                from: Some(export.source.span.shrink(1).source_text(source.text).to_owned()),
                is_type: export.export_kind == ast::ImportOrExportKind::Type,
            }
        } else if let AstKind::ExportAllDeclaration(export) = ast_kind {
            Self::export_all(source, export)
        } else if let AstKind::TSExportAssignment(_) | AstKind::TSNamespaceExportDeclaration(_) = ast_kind {
            Self::ExportAssignment
        } else if let AstKind::ExpressionStatement(statement) = ast_kind {
            Self::ExpressionStatement {
                expression: statement.expression.node_id().index(),
            }
        } else if let AstKind::TSExternalModuleDeclaration(module) = ast_kind {
            Self::ModuleDeclaration {
                name: module.id.span.shrink(1).source_text(source.text).to_owned(),
                is_declare: module.declare,
            }
        } else if let AstKind::TSModuleBlock(_) = ast_kind {
            Self::ModuleBlock
        } else if let AstKind::TSObjectKeyword(_) = ast_kind {
            Self::ObjectKeyword
        } else if let AstKind::Class(class) = ast_kind {
            Self::class(source, class)
        } else if let AstKind::ClassBody(_) = ast_kind {
            Self::ClassBody
        } else if let AstKind::MethodDefinition(method) = ast_kind {
            Self::class_method(source, method)
        } else if let AstKind::PropertyDefinition(property) = ast_kind {
            Self::class_property(source, property)
        } else if let AstKind::Function(function) = ast_kind {
            Self::Function(Function::new(source, function))
        } else if let AstKind::ArrowFunctionExpression(arrow) = ast_kind {
            Self::Function(Function::arrow(source, arrow))
        } else if let AstKind::FormalParameters(_) = ast_kind {
            Self::Params
        } else if let AstKind::FormalParameter(param) = ast_kind {
            Self::param(source, param)
        } else if let AstKind::FunctionBody(_) = ast_kind {
            Self::FunctionBody
        } else if let AstKind::VariableDeclaration(variables) = ast_kind {
            Self::variables(variables)
        } else if let AstKind::VariableDeclarator(declarator) = ast_kind {
            Self::declarator(source, declarator)
        } else if let AstKind::TSEnumDeclaration(declaration) = ast_kind {
            Self::Enum {
                name: declaration.id.span.source_text(source.text).to_owned(),
                members: declaration.body.members.iter().map(|member| EnumMember::new(source, member)).collect(),
            }
        } else if let AstKind::TSTypeAliasDeclaration(alias) = ast_kind {
            Self::TypeDeclaration {
                name: alias.id.span.source_text(source.text).to_owned(),
                is_interface: false,
                extends: None,
            }
        } else if let AstKind::TSInterfaceDeclaration(interface) = ast_kind {
            Self::TypeDeclaration {
                name: interface.id.span.source_text(source.text).to_owned(),
                is_interface: true,
                extends: interface.extends.first().map(|first| source.position(first.span.start)),
            }
        } else if let AstKind::TSPropertySignature(property) = ast_kind {
            Self::property_signature(source, property)
        } else if let AstKind::TSTypeReference(reference) = ast_kind {
            Self::type_reference(source, reference)
        } else if let AstKind::TSUnionType(_) = ast_kind {
            Self::TypeUnion
        } else if let AstKind::TSArrayType(_) = ast_kind {
            Self::TypeArray
        } else if let AstKind::IdentifierReference(identifier) = ast_kind {
            Self::identifier(source, semantic, identifier)
        } else if let AstKind::StaticMemberExpression(member) = ast_kind {
            Self::member(source, member)
        } else if let AstKind::ImportMeta(_) = ast_kind {
            Self::ImportMeta
        } else if let AstKind::CallExpression(call) = ast_kind {
            Self::call(call)
        } else if let AstKind::NewExpression(new) = ast_kind {
            Self::new_expression(new)
        } else if let AstKind::BinaryExpression(binary) = ast_kind {
            Self::binary(binary)
        } else if let AstKind::LogicalExpression(logical) = ast_kind {
            Self::logical(logical)
        } else if let AstKind::UnaryExpression(unary) = ast_kind {
            Self::unary(unary)
        } else if let AstKind::ConditionalExpression(conditional) = ast_kind {
            Self::conditional(conditional)
        } else if let AstKind::IfStatement(statement) = ast_kind {
            Self::if_statement(statement)
        } else if let AstKind::ParenthesizedExpression(parenthesized) = ast_kind {
            Self::parenthesized(parenthesized)
        } else if let AstKind::TSAsExpression(cast) = ast_kind {
            Self::type_cast(&cast.expression)
        } else if let AstKind::TSSatisfiesExpression(cast) = ast_kind {
            Self::type_cast(&cast.expression)
        } else if let AstKind::TSNonNullExpression(cast) = ast_kind {
            Self::type_cast(&cast.expression)
        } else if let AstKind::TSInstantiationExpression(cast) = ast_kind {
            Self::type_cast(&cast.expression)
        } else if let AstKind::TSTypeAssertion(assertion) = ast_kind {
            Self::type_assertion(assertion)
        } else if let AstKind::ObjectExpression(_) = ast_kind {
            Self::Object
        } else if let AstKind::ObjectProperty(property) = ast_kind {
            Self::object_property(property)
        } else if let AstKind::ObjectMethodProperty(property) = ast_kind {
            Self::object_method(property)
        } else if let AstKind::NumericLiteral(literal) = ast_kind {
            Self::number(literal)
        } else if let AstKind::StringLiteral(literal) = ast_kind {
            Self::string(source, literal)
        } else if let AstKind::TemplateElement(element) = ast_kind {
            Self::template_text(source, element)
        } else if let AstKind::NullLiteral(_) = ast_kind {
            Self::Null
        } else if let AstKind::BooleanLiteral(_) = ast_kind {
            Self::Boolean
        } else if let AstKind::JSXElement(element) = ast_kind {
            Self::jsx_element(source, element)
        } else if let AstKind::JSXFragment(_) = ast_kind {
            Self::JsxFragment
        } else if let AstKind::JSXOpeningElement(_) = ast_kind {
            Self::JsxOpening
        } else if let AstKind::JSXAttribute(attribute) = ast_kind {
            Self::jsx_attribute(source, attribute)
        } else if let AstKind::JSXExpressionContainer(container) = ast_kind {
            Self::jsx_expression(container)
        } else {
            Self::Other
        }
    }

    fn import(source: &Source<'_>, import: &ast::ImportDeclaration) -> Self {
        let path_without_quotes = import.source.span.shrink(1);
        Self::Import {
            from: path_without_quotes.source_text(source.text).to_owned(),
            is_type: import.import_kind == ast::ImportOrExportKind::Type,
        }
    }

    fn import_name(source: &Source<'_>, specifier: &ast::ImportSpecifier) -> Self {
        let imported = if let ast::ModuleExportName::StringLiteral(literal) = &specifier.imported {
            literal.span.shrink(1)
        } else {
            specifier.imported.span()
        };
        Self::ImportName {
            imported: imported.source_text(source.text).to_owned(),
            local: specifier.local.span.source_text(source.text).to_owned(),
            is_type: specifier.import_kind == ast::ImportOrExportKind::Type,
        }
    }

    fn import_default(source: &Source<'_>, specifier: &ast::ImportDefaultSpecifier) -> Self {
        Self::ImportDefault {
            name: specifier.local.span.source_text(source.text).to_owned(),
        }
    }

    fn export_name(source: &Source<'_>, specifier: &ast::ExportSpecifier, parent: AstKind) -> Self {
        let name = if let ast::ModuleExportName::IdentifierReference(local) = &specifier.local {
            Some(local.span.source_text(source.text).to_owned())
        } else {
            None
        };

        let is_type_specifier = specifier.export_kind == ast::ImportOrExportKind::Type;
        let is_in_type_export = if let AstKind::ExportNamedDeclaration(export) = parent {
            export.export_kind == ast::ImportOrExportKind::Type
        } else if let AstKind::ExportFromDeclaration(export) = parent {
            export.export_kind == ast::ImportOrExportKind::Type
        } else {
            false
        };

        Self::ExportName {
            name,
            is_type: is_type_specifier || is_in_type_export,
        }
    }

    fn export_all(source: &Source<'_>, export: &ast::ExportAllDeclaration) -> Self {
        Self::ExportAll {
            from: export.source.span.shrink(1).source_text(source.text).to_owned(),
            is_type: export.export_kind == ast::ImportOrExportKind::Type,
        }
    }

    fn class(source: &Source<'_>, class: &ast::Class) -> Self {
        let name = class.id.as_ref().map(|id| id.span.source_text(source.text).to_owned());

        let extends = if let Some(heritage) = &class.heritage
            && let ast::Expression::Identifier(parent_class) = heritage.expression.without_parentheses()
        {
            Some(parent_class.span.source_text(source.text).to_owned())
        } else {
            None
        };

        let type_arguments = class.heritage.as_ref().and_then(|heritage| heritage.type_arguments.as_ref());
        let extends_types = type_arguments.into_iter().flat_map(|arguments| &arguments.params).map(|argument| argument.node_id().index());

        Self::Class {
            name,
            extends,
            has_extends: class.heritage.is_some(),
            extends_types: extends_types.collect(),
        }
    }

    fn class_method(source: &Source<'_>, method: &ast::MethodDefinition) -> Self {
        let name = if let ast::PropertyKey::StaticIdentifier(identifier) = &method.key {
            identifier.span.source_text(source.text).to_owned()
        } else if let ast::PropertyKey::StringLiteral(literal) = &method.key {
            literal.span.shrink(1).source_text(source.text).to_owned()
        } else {
            String::new()
        };

        let has_private_keyword = method.accessibility == Some(ast::TSAccessibility::Private);
        let hash_name = if let ast::PropertyKey::PrivateIdentifier(identifier) = &method.key {
            Some(identifier.span.source_text(source.text).trim_start_matches('#').to_owned())
        } else {
            None
        };

        let mut decorators = Vec::new();
        for decorator in &method.decorators {
            let callee = if let ast::Expression::CallExpression(call) = &decorator.expression {
                &call.callee
            } else {
                &decorator.expression
            };
            if let ast::Expression::Identifier(identifier) = callee {
                decorators.push(identifier.span.source_text(source.text).to_owned());
            }
        }

        Self::ClassMethod {
            name,
            is_static: method.r#static,
            is_private: has_private_keyword || hash_name.is_some(),
            hash_name,
            is_constructor: method.kind == ast::MethodDefinitionKind::Constructor,
            is_override: method.r#override,
            decorators,
        }
    }

    fn class_property(source: &Source<'_>, property: &ast::PropertyDefinition) -> Self {
        let name = if let ast::PropertyKey::StaticIdentifier(identifier) = &property.key {
            identifier.span.source_text(source.text).to_owned()
        } else if let ast::PropertyKey::StringLiteral(literal) = &property.key {
            literal.span.shrink(1).source_text(source.text).to_owned()
        } else {
            String::new()
        };

        let has_private_keyword = property.accessibility == Some(ast::TSAccessibility::Private);
        let has_hash_name = matches!(property.key, ast::PropertyKey::PrivateIdentifier(_));

        Self::ClassProperty {
            name,
            is_static: property.r#static,
            is_private: has_private_keyword || has_hash_name,
            value: property.value.as_ref().map(|value| value.node_id().index()),
        }
    }

    fn param(source: &Source<'_>, param: &ast::FormalParameter) -> Self {
        let plain_name = Name::from_pattern(source, &param.pattern);
        Self::Param {
            name: plain_name.map_or_default(|name| name.text),
            type_annotation: param.type_annotation.as_ref().map(|annotation| annotation.type_annotation.node_id().index()),
        }
    }

    fn variables(variables: &ast::VariableDeclaration) -> Self {
        Self::Variables {
            is_const: variables.kind == ast::VariableDeclarationKind::Const,
            is_declare: variables.declare,
        }
    }

    fn declarator(source: &Source<'_>, declarator: &ast::VariableDeclarator) -> Self {
        let type_annotation = declarator.type_annotation.as_ref().map(|annotation| annotation.type_annotation.node_id().index());
        let init = declarator.init.as_ref().map(|init| init.node_id().index());

        Self::Declarator {
            declared: DeclarationKind::new(source, &declarator.id),
            type_annotation,
            init,
        }
    }

    fn property_signature(source: &Source<'_>, property: &ast::TSPropertySignature) -> Self {
        let name = if let ast::PropertyKey::StaticIdentifier(identifier) = &property.key {
            Some(identifier.span.source_text(source.text).to_owned())
        } else if let ast::PropertyKey::StringLiteral(literal) = &property.key {
            Some(literal.span.shrink(1).source_text(source.text).to_owned())
        } else {
            None
        };

        let type_annotation = property.type_annotation.as_ref().map(|annotation| annotation.type_annotation.node_id().index());

        Self::PropertySignature { name, type_annotation }
    }

    fn type_reference(source: &Source<'_>, reference: &ast::TSTypeReference) -> Self {
        Self::TypeReference {
            name: reference.type_name.span().source_text(source.text).to_owned(),
        }
    }

    fn identifier(source: &Source<'_>, semantic: &Semantic, identifier: &ast::IdentifierReference) -> Self {
        let scoping = semantic.scoping();
        let reference = identifier.reference_id.get();
        let symbol = reference.and_then(|reference| scoping.get_reference(reference).symbol_id());
        let declaration = symbol.map(|symbol| scoping.symbol_declaration(symbol).index());

        Self::Identifier {
            name: identifier.span.source_text(source.text).to_owned(),
            declaration,
        }
    }

    fn member(source: &Source<'_>, member: &ast::StaticMemberExpression) -> Self {
        Self::Member {
            object: member.object.node_id().index(),
            property: member.property.span.source_text(source.text).to_owned(),
        }
    }

    fn call(call: &ast::CallExpression) -> Self {
        let arguments = call.arguments.iter().map(|argument| argument.node_id().index());
        Self::Call {
            callee: call.callee.node_id().index(),
            arguments: arguments.collect(),
        }
    }

    fn new_expression(new: &ast::NewExpression) -> Self {
        Self::New {
            callee: new.callee.node_id().index(),
            arguments: new.arguments.iter().map(|argument| argument.node_id().index()).collect(),
        }
    }

    fn binary(binary: &ast::BinaryExpression) -> Self {
        Self::Binary {
            operator: binary.operator.as_str(),
            left: binary.left.node_id().index(),
            right: binary.right.node_id().index(),
        }
    }

    fn logical(logical: &ast::LogicalExpression) -> Self {
        Self::Logical {
            operator: logical.operator.as_str(),
            left: logical.left.node_id().index(),
            right: logical.right.node_id().index(),
        }
    }

    fn unary(unary: &ast::UnaryExpression) -> Self {
        Self::Unary {
            operator: unary.operator.as_str(),
            argument: unary.argument.node_id().index(),
        }
    }

    fn conditional(conditional: &ast::ConditionalExpression) -> Self {
        Self::Conditional {
            test: conditional.test.node_id().index(),
            consequent: conditional.consequent.node_id().index(),
            alternate: conditional.alternate.node_id().index(),
        }
    }

    fn if_statement(statement: &ast::IfStatement) -> Self {
        Self::If {
            consequent: statement.consequent.node_id().index(),
            alternate: statement.alternate.as_ref().map(|alternate| alternate.node_id().index()),
        }
    }

    fn parenthesized(parenthesized: &ast::ParenthesizedExpression) -> Self {
        Self::Parenthesized {
            inner: parenthesized.expression.node_id().index(),
        }
    }

    fn type_cast(inner: &ast::Expression) -> Self {
        Self::TypeCast { inner: inner.node_id().index() }
    }

    fn type_assertion(assertion: &ast::TSTypeAssertion) -> Self {
        Self::TypeAssertion {
            inner: assertion.expression.node_id().index(),
        }
    }

    fn object_property(property: &ast::ObjectProperty) -> Self {
        Self::ObjectProperty {
            is_method: false,
            value: property.value.node_id().index(),
        }
    }

    fn object_method(property: &ast::ObjectMethodProperty) -> Self {
        Self::ObjectProperty {
            is_method: true,
            value: property.value.node_id().index(),
        }
    }

    const fn number(literal: &ast::NumericLiteral) -> Self {
        Self::Number(literal.value)
    }

    fn string(source: &Source<'_>, literal: &ast::StringLiteral) -> Self {
        let value_without_quotes = literal.span.shrink(1);
        Self::String {
            value: value_without_quotes.source_text(source.text).to_owned(),
        }
    }

    fn template_text(source: &Source<'_>, element: &ast::TemplateElement) -> Self {
        Self::TemplateText {
            raw: element.span.source_text(source.text).to_owned(),
        }
    }

    fn jsx_element(source: &Source<'_>, element: &ast::JSXElement) -> Self {
        let tag = if let ast::JSXElementName::IdentifierReference(component) = &element.opening_element.name {
            Some(component.span.source_text(source.text).to_owned())
        } else {
            None
        };

        let children = element.children.iter().map(|child| child.node_id().index());

        Self::JsxElement {
            tag,
            opening: element.opening_element.node_id().index(),
            children: children.collect(),
        }
    }

    fn jsx_attribute(source: &Source<'_>, attribute: &ast::JSXAttribute) -> Self {
        let name = if let ast::JSXAttributeName::Identifier(name) = &attribute.name {
            name.span.source_text(source.text).to_owned()
        } else {
            String::new()
        };

        let value = attribute.value.as_ref().map(|value| value.node_id().index());

        Self::JsxAttribute { name, value }
    }

    fn jsx_expression(container: &ast::JSXExpressionContainer) -> Self {
        let expression = container.expression.as_expression();
        Self::JsxExpression {
            expression: expression.map(|expression| expression.node_id().index()),
        }
    }
}
