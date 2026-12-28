use std::path::Path;

use oxc_ast::AstKind;
use oxc_ast::ast::Expression;
use oxc_ast::ast::VariableDeclarationKind;
use oxc_semantic::AstNodes;
use oxc_semantic::NodeId;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "page-action-read",
    reason: Some("`action` finds the page with `useContext`, which works only while Solid makes the component. In an event handler, the read throws."),
};

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    if !path.starts_with("src/page") || !file.is_tsx {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    let nodes = file.semantic.nodes();
    for node in nodes.iter() {
        let AstKind::StaticMemberExpression(member) = node.kind() else { continue };
        let Expression::Identifier(object) = &member.object else { continue };
        let page = object.name.as_str();
        let is_page_action = page.ends_with("Page") && member.property.name == "action";
        if !is_page_action || is_component_constant(nodes, node.id()) {
            continue;
        }
        let (line, column) = file.position(member.span.start);
        let problem = format!("`{page}.action` is read outside a constant at the top of a component.");
        let fix = format!("Declare `const pageAction = {page}.action;` directly in the component body, and use `pageAction`.");
        diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
    }
    diagnostics
}

/// `value` is the full value of a `const` that is directly in the body of a top-level function declaration.
fn is_component_constant(nodes: &AstNodes, value: NodeId) -> bool {
    let mut ancestors = nodes.ancestor_kinds(value);
    let Some(AstKind::VariableDeclarator(_)) = ancestors.next() else { return false };
    let Some(AstKind::VariableDeclaration(variables)) = ancestors.next() else { return false };
    let Some(AstKind::FunctionBody(_)) = ancestors.next() else { return false };
    let Some(AstKind::Function(_)) = ancestors.next() else { return false };
    let function_parent = ancestors.find(|kind| !matches!(kind, AstKind::ExportDeclaration(_) | AstKind::ExportDefaultDeclaration(_)));
    variables.kind == VariableDeclarationKind::Const && matches!(function_parent, Some(AstKind::Program(_)))
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use oxc_ast::AstKind;

    use ian_lint_core::file::ts::TsFile;

    use super::is_component_constant;

    #[test]
    fn a_component_constant_is_directly_in_a_top_level_function() {
        let is_constant = |source: &str| {
            let file = TsFile::parse(Path::new("a.tsx"), source).unwrap();
            let nodes = file.semantic.nodes();
            let value = nodes.iter().find(|node| matches!(node.kind(), AstKind::StaticMemberExpression(_))).unwrap();
            is_component_constant(nodes, value.id())
        };
        assert!(is_constant("function A() { const b = c.d; }"));
        assert!(is_constant("export function A() { const b = c.d; }"));
        assert!(is_constant("export default function A() { const b = c.d; }"));
        assert!(!is_constant("function A() { let b = c.d; }"));
        assert!(!is_constant("function A() { const b = c.d(); }"));
        assert!(!is_constant("function A() { if (b) { const b = c.d; } }"));
        assert!(!is_constant("function A() { function B() { const b = c.d; } }"));
        assert!(!is_constant("const b = c.d;"));
    }
}
