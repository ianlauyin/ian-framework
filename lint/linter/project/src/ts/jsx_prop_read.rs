use std::path::Path;

use oxc_ast::AstKind;
use oxc_ast::ast::ArrayPatternElement;
use oxc_ast::ast::BindingPattern;
use oxc_ast::ast::CallExpression;
use oxc_ast::ast::Declaration;
use oxc_ast::ast::Expression;
use oxc_ast::ast::FormalParameter;
use oxc_ast::ast::JSXAttributeValue;
use oxc_ast::ast::JSXElementName;
use oxc_ast::ast::JSXOpeningElement;
use oxc_ast::ast::LogicalOperator;
use oxc_ast::ast::TSSignature;
use oxc_ast::ast::TSType;
use oxc_ast::ast::TSTypeName;
use oxc_ast::ast::UnaryOperator;
use oxc_semantic::SymbolId;
use oxc_span::GetSpan as _;
use oxc_span::Span;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::file::ts::ext::JsxOpeningElementExt as _;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "jsx-prop-read",
    reason: Some("In Solid, a JSX prop is a getter: each read makes its elements again. Only one copy is in the page, but the effects of each copy run."),
};

const CONDITIONAL_COMPONENTS: [&str; 2] = ["Show", "Match"];
const CONDITION_ATTRIBUTE: &str = "when";

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    if !path.starts_with("src") || !file.is_tsx {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    let nodes = file.semantic.nodes();
    let scoping = file.semantic.scoping();
    for (_, function) in file.functions() {
        let Some(parameter) = function.params.items.first() else { continue };
        let BindingPattern::BindingIdentifier(props) = &parameter.pattern else { continue };
        let jsx_prop_names = jsx_prop_names(file, parameter);
        if jsx_prop_names.is_empty() {
            continue;
        }
        let props_symbols = props_symbols(file, props.symbol_id());
        for reference in props_symbols.iter().flat_map(|symbol| scoping.get_resolved_references(*symbol)) {
            let AstKind::StaticMemberExpression(prop_read) = nodes.parent_kind(reference.node_id()) else {
                continue;
            };
            let prop_name = prop_read.property.name.as_str();
            if !jsx_prop_names.contains(&prop_name) {
                continue;
            }
            let is_read_after_its_condition = nodes.ancestor_kinds(reference.node_id()).any(|ancestor| {
                let condition = guarding_condition(ancestor, prop_read.span).map(without_boolean_cast);
                condition.is_some_and(|condition| is_prop_read(file, condition, prop_name, &props_symbols))
            });
            if is_read_after_its_condition {
                let read_text = file.text(prop_read);
                let (line, column) = file.position(prop_read.span.start);
                let problem = format!("`{read_text}` is read again after its condition.");
                let fix = format!("Use the callback of `<Show>`: `{{{prop_name} => {prop_name}()}}`, or `{{{prop_name} => {prop_name}}}` with `keyed`.");
                diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
            }
        }
    }
    diagnostics
}

/// The members with the type `JSX.Element` in the type of `parameter`.
fn jsx_prop_names(file: &TsFile, parameter: &FormalParameter<'static>) -> Vec<&'static str> {
    let Some(members) = props_type_members(file, parameter) else { return Vec::new() };
    let names = members.iter().filter_map(|member| {
        let TSSignature::TSPropertySignature(property) = member else { return None };
        let property_type = property.type_annotation.as_ref()?;
        let name = file.property_name(&property.key)?;
        is_jsx_element_type(file, &property_type.type_annotation).then_some(name)
    });
    names.collect()
}

/// The members of the type of `parameter`: an inline type, or an interface of the file.
fn props_type_members<'a>(file: &'a TsFile, parameter: &'a FormalParameter<'static>) -> Option<&'a [TSSignature<'static>]> {
    let props_type = &parameter.type_annotation.as_ref()?.type_annotation;
    if let TSType::TSTypeLiteral(literal) = props_type {
        return Some(literal.members.as_slice());
    }
    let TSType::TSTypeReference(reference) = props_type else { return None };
    let TSTypeName::IdentifierReference(type_name) = &reference.type_name else { return None };
    file.declarations().find_map(|(_, declaration)| {
        let Declaration::TSInterfaceDeclaration(interface) = declaration else { return None };
        (interface.id.name == type_name.name).then_some(interface.body.body.as_slice())
    })
}

/// `props`, and each variable of `const [own, rest] = splitProps(props, ...)`.
fn props_symbols(file: &TsFile, props: SymbolId) -> Vec<SymbolId> {
    let nodes = file.semantic.nodes();
    let mut symbols = vec![props];
    for reference in file.semantic.scoping().get_resolved_references(props) {
        let call_id = nodes.parent_id(reference.node_id());
        let AstKind::CallExpression(call) = nodes.kind(call_id) else { continue };
        let AstKind::VariableDeclarator(declarator) = nodes.parent_kind(call_id) else { continue };
        let BindingPattern::ArrayPattern(split_variables) = &declarator.id else { continue };
        if !is_call_of(call, "splitProps") {
            continue;
        }
        for variable in &split_variables.elements {
            if let ArrayPatternElement::BindingIdentifier(id) = variable {
                symbols.push(id.symbol_id());
            }
        }
    }
    symbols
}

/// `expression` is `props.prop_name`, with `props` one of `props_symbols`.
fn is_prop_read(file: &TsFile, expression: &Expression, prop_name: &str, props_symbols: &[SymbolId]) -> bool {
    let Expression::StaticMemberExpression(member) = expression else { return false };
    let Expression::Identifier(object) = &member.object else { return false };
    member.property.name == prop_name && file.symbol(object).is_some_and(|symbol| props_symbols.contains(&symbol))
}

fn is_jsx_element_type(file: &TsFile, ty: &TSType) -> bool {
    if let TSType::TSUnionType(union) = ty {
        return union.types.iter().any(|member| is_jsx_element_type(file, member));
    }
    if let TSType::TSArrayType(array) = ty {
        return is_jsx_element_type(file, &array.element_type);
    }
    let TSType::TSTypeReference(reference) = ty else { return false };
    matches!(file.text(&reference.type_name), "JSXElement" | "JSX.Element")
}

/// `condition` of `condition ? read : null`, `condition && read` and `<Show when={condition}>read</Show>`.
fn guarding_condition(node: AstKind<'static>, read_span: Span) -> Option<&'static Expression<'static>> {
    if let AstKind::ConditionalExpression(conditional) = node {
        return conditional.consequent.span().contains_inclusive(read_span).then_some(&conditional.test);
    }
    if let AstKind::LogicalExpression(logical) = node {
        let is_in_right_of_and = logical.operator == LogicalOperator::And && logical.right.span().contains_inclusive(read_span);
        return is_in_right_of_and.then_some(&logical.left);
    }
    let AstKind::JSXElement(element) = node else { return None };
    let opening = &element.opening_element;
    let JSXElementName::IdentifierReference(tag) = &opening.name else { return None };
    let is_conditional_component = CONDITIONAL_COMPONENTS.contains(&tag.name.as_str());
    let is_in_children = !opening.span.contains_inclusive(read_span);
    if is_conditional_component && is_in_children { condition_attribute_value(opening) } else { None }
}

/// `condition` of `<Show when={condition}>`.
fn condition_attribute_value(opening: &'static JSXOpeningElement<'static>) -> Option<&'static Expression<'static>> {
    let Some(JSXAttributeValue::ExpressionContainer(value)) = &opening.attribute(CONDITION_ATTRIBUTE)?.value else {
        return None;
    };
    value.expression.as_expression()
}

/// `value` of `Boolean(value)`, `!!value` and `(value)`.
fn without_boolean_cast<'a, 'b>(condition: &'b Expression<'a>) -> &'b Expression<'a> {
    let condition = condition.without_parentheses();
    if let Expression::CallExpression(call) = condition
        && is_call_of(call, "Boolean")
        && let [argument] = call.arguments.as_slice()
        && let Some(value) = argument.as_expression()
    {
        return without_boolean_cast(value);
    }
    if let Some(inner) = negation_operand(condition)
        && let Some(value) = negation_operand(inner.without_parentheses())
    {
        return without_boolean_cast(value);
    }
    condition
}

/// `value` of `!value`.
fn negation_operand<'a, 'b>(expression: &'b Expression<'a>) -> Option<&'b Expression<'a>> {
    let Expression::UnaryExpression(unary) = expression else { return None };
    (unary.operator == UnaryOperator::LogicalNot).then_some(&unary.argument)
}

fn is_call_of(call: &CallExpression, function: &str) -> bool {
    matches!(&call.callee, Expression::Identifier(callee) if callee.name == function)
}
