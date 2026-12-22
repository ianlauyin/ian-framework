use std::collections::HashSet;
use std::path::Path;

use oxc_ast::AstKind;
use oxc_ast::ast::{Argument, ArrayPatternElement, BindingPattern, CallExpression, Expression, IdentifierReference};
use oxc_semantic::{AstNode, AstNodes, NodeId};

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "effect-explicit-dependencies",
    reason: Some("An effect that sets a state that it reads runs again when the user types, and overwrites the input."),
};

/// The functions that run their function later.
const DEFER_FUNCTIONS: [&str; 9] = [
    "setTimeout",
    "setInterval",
    "requestAnimationFrame",
    "queueMicrotask",
    "then",
    "catch",
    "finally",
    "onCleanup",
    "addEventListener",
];

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    if !path.starts_with("src") {
        return diagnostics;
    }
    let nodes = file.semantic.nodes();
    let setters = setter_names(nodes);
    for node in nodes.iter() {
        let AstKind::CallExpression(effect) = node.kind() else { continue };
        let Expression::Identifier(name) = &effect.callee else { continue };
        let name = name.name.as_str();
        if !matches!(name, "createEffect" | "createRenderEffect" | "createComputed") {
            continue;
        }
        let Some(callback) = effect.arguments.first().and_then(Argument::as_expression) else { continue };
        let Some(effect_function) = function_node(file, callback) else { continue };
        if let Some(state_call) = first_state_call(file, &setters, effect_function, &mut Vec::new()) {
            let (line, column) = file.position(effect.span.start);
            let problem = format!("The first function of the effect calls `{state_call}` and tracks each read, so it can overwrite user input.");
            let fix = format!(
                "Read the values in the first function and set the state in the second function: `{name}(() => props.value, value => ...)`. \
                 If `{state_call}` runs later, add the function that defers it to `DEFER_FUNCTIONS` in `lint/shared_rules/src/ts/effect_explicit_dependencies.rs` of the framework."
            );
            diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
        }
    }
    diagnostics
}

/// The setters of `createSignal` and `createStore` in the file.
fn setter_names<'a>(nodes: &AstNodes<'a>) -> HashSet<&'a str> {
    let mut setters = HashSet::new();
    for node in nodes.iter() {
        if let AstKind::VariableDeclarator(declarator) = node.kind()
            && let BindingPattern::ArrayPattern(names) = &declarator.id
            && let Some(Expression::CallExpression(value)) = &declarator.init
            && matches!(&value.callee, Expression::Identifier(callee) if matches!(callee.name.as_str(), "createSignal" | "createStore"))
            && let Some(ArrayPatternElement::BindingIdentifier(setter)) = names.elements.get(1)
        {
            setters.insert(setter.name.as_str());
        }
    }
    setters
}

/// The function of `() => ...`, or of `load` when the file declares it.
fn function_node(file: &TsFile, expression: &Expression) -> Option<NodeId> {
    let is_function = |value: &Expression| matches!(value, Expression::FunctionExpression(_) | Expression::ArrowFunctionExpression(_));
    let expression = expression.without_parentheses();
    if is_function(expression) {
        return Some(expression.node_id());
    }
    let Expression::Identifier(name) = expression else { return None };
    let declaration = declaration(file, name)?;
    if let AstKind::VariableDeclarator(declarator) = declaration.kind() {
        let value = declarator.init.as_ref()?.without_parentheses();
        return is_function(value).then(|| value.node_id());
    }
    matches!(declaration.kind(), AstKind::Function(_)).then(|| declaration.id())
}

/// The node that declares the variable or the function.
fn declaration<'a>(file: &'a TsFile, name: &IdentifierReference) -> Option<&'a AstNode<'a>> {
    Some(file.semantic.symbol_declaration(file.symbol(name)?))
}

/// The first call that changes state when `function` runs, also in the functions of the file that it calls:
/// `load() -> setText(...)`.
fn first_state_call(file: &TsFile, setters: &HashSet<&str>, function: NodeId, visited: &mut Vec<NodeId>) -> Option<String> {
    if visited.contains(&function) {
        return None;
    }
    visited.push(function);
    let nodes = file.semantic.nodes();
    // The nodes in a node come right after it in the node list.
    let inner_nodes = || nodes.iter().skip(function.index() + 1).take_while(|inner| nodes.parent_id(inner.id()) >= function);
    // The code after an `await` runs later, and the effect does not track its reads.
    let first_await = inner_nodes().find_map(|inner| {
        let AstKind::AwaitExpression(expression) = inner.kind() else { return None };
        (!is_deferred(nodes, inner.id(), function)).then_some(expression.span.start)
    });
    inner_nodes().find_map(|inner| {
        let AstKind::CallExpression(call) = inner.kind() else { return None };
        if first_await.is_some_and(|start| call.span.end > start) || is_deferred(nodes, inner.id(), function) {
            return None;
        }
        state_call_text(setters, call).or_else(|| {
            let Expression::Identifier(name) = &call.callee else { return None };
            let state_call = first_state_call(file, setters, function_node(file, &call.callee)?, visited)?;
            Some(format!("{}() -> {state_call}", name.name.as_str()))
        })
    })
}

/// A nested function between `node` and `function` defers the node: `setTimeout(() => setText(...))`.
/// A function that is not an argument of a call is stored, so it also runs later.
fn is_deferred(nodes: &AstNodes, node: NodeId, function: NodeId) -> bool {
    nodes
        .ancestors(node)
        .take_while(|ancestor| ancestor.id() != function)
        .filter(|ancestor| matches!(ancestor.kind(), AstKind::Function(_) | AstKind::ArrowFunctionExpression(_)))
        .any(|nested| {
            let parent = nodes.ancestor_kinds(nested.id()).find(|parent| !matches!(parent, AstKind::ParenthesizedExpression(_)));
            let Some(AstKind::CallExpression(caller)) = parent else { return true };
            caller.callee_name().is_some_and(|name| DEFER_FUNCTIONS.contains(&name))
        })
}

/// `setText(...)`, when the call changes state.
fn state_call_text(setters: &HashSet<&str>, call: &CallExpression) -> Option<String> {
    if let Expression::Identifier(name) = &call.callee
        && setters.contains(name.name.as_str())
    {
        let value = call.arguments.last();
        let cleared = matches!(value, Some(Argument::NullLiteral(_) | Argument::BooleanLiteral(_))) || matches!(value, Some(Argument::Identifier(identifier)) if identifier.name == "undefined");
        return (!cleared).then(|| format!("{}(...)", name.name.as_str()));
    }
    None
}
