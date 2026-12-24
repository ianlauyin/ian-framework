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
    id: "page-action-first",
    reason: Some("`action` reads the page from the context. An event handler runs with no owner, so the read throws there."),
};

const PROPERTY: &str = "action";
const SUFFIX: &str = "Page";

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    if path.starts_with("test") {
        return Vec::new();
    }
    let nodes = file.semantic.nodes();
    let mut diagnostics = Vec::new();
    for node in nodes.iter() {
        let AstKind::StaticMemberExpression(member) = node.kind() else { continue };
        let Expression::Identifier(page) = &member.object else { continue };
        let page = page.name.as_str();
        if member.property.name != PROPERTY || !page.ends_with(SUFFIX) || is_component_constant(nodes, node.id()) {
            continue;
        }
        let (line, column) = file.position(member.span.start);
        let problem = format!("`{page}.{PROPERTY}` is not a constant at the top of a component.");
        let fix = format!("Declare `const pageAction = {page}.{PROPERTY};` as a statement of the component body, and use the constant.");
        diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
    }
    diagnostics
}

/// The member expression is the full value of a `const` that is a direct statement of the body of a top-level
/// function declaration.
fn is_component_constant(nodes: &AstNodes, member: NodeId) -> bool {
    let mut ancestors = nodes.ancestor_kinds(member);
    // A member expression directly in a declarator is its value.
    let is_const = matches!(ancestors.next(), Some(AstKind::VariableDeclarator(_)))
        && matches!(ancestors.next(), Some(AstKind::VariableDeclaration(variables)) if variables.kind == VariableDeclarationKind::Const);
    let is_in_function = matches!(ancestors.next(), Some(AstKind::FunctionBody(_))) && matches!(ancestors.next(), Some(AstKind::Function(_)));
    let mut around_function = ancestors.skip_while(|kind| matches!(kind, AstKind::ExportDeclaration(_) | AstKind::ExportDefaultDeclaration(_)));
    is_const && is_in_function && matches!(around_function.next(), Some(AstKind::Program(_)))
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use ian_lint_core::diagnostic::Diagnostic;

    use super::diagnose;

    use crate::ts::tests::with_source;

    fn diagnostics(source: &str) -> Vec<Diagnostic> {
        with_source(Path::new("src/page/login/Main/index.tsx"), source, diagnose)
    }

    #[test]
    fn a_constant_at_the_top_of_a_component_passes() {
        let source = "\
export function Form() {
    const t = () => i18n.dict();
    const pageAction = loginPage.action;
    const mainAction = mainPage.action;
    const pageState = loginPage.state;
    return <button disabled={loginPage.loading} onClick={() => pageAction.submit(event.action)} />;
}
function Other() {
    const pageAction = loginPage.action;
    return <button onClick={() => pageAction.reset()} />;
}
export default function Root() {
    const pageAction = loginPage.action;
    return <Form />;
}
";
        assert!(diagnostics(source).is_empty());
    }

    #[test]
    fn a_read_in_a_handler_fails() {
        let source = "\
export function Field(props) {
    const setTerm = (term) => loginPage.action.setTerm(term);
    return <input onInput={(event) => loginPage.action.setField(event.currentTarget.value)} />;
}
";
        let found = diagnostics(source);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].line, 2);
        assert_eq!(found[0].column, 31);
        assert_eq!(found[0].rule.id, "page-action-first");
        assert_eq!(found[0].problem, "`loginPage.action` is not a constant at the top of a component.");
        assert_eq!(
            found[0].fix.as_deref().unwrap_or_default(),
            "Declare `const pageAction = loginPage.action;` as a statement of the component body, and use the constant."
        );
        assert_eq!(found[1].line, 3);
    }

    #[test]
    fn a_read_outside_the_top_of_a_component_fails() {
        let source = "\
const topAction = loginPage.action;
export function Form() {
    let pageAction = loginPage.action;
    if (ready) {
        const lateAction = loginPage.action;
    }
    function helper() {
        const helperAction = loginPage.action;
    }
    const {submit} = loginPage.action;
    return <Form />;
}
";
        let lines: Vec<u32> = diagnostics(source).iter().map(|item| item.line).collect();
        assert_eq!(lines, [1, 3, 5, 8]);
    }
}
