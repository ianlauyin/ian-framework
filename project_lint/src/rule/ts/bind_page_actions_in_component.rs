// `{page}.actions` is not a constant at the top of a component.
// Declare `const pageAction = {page}.actions;` as a statement of the component body, and use the constant.
// Why a lint rule: `action` reads the page from the context. An event handler runs with no owner, so the read throws there.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::place::in_tests;
use crate::file::ts::ParsedTypeScriptFile;
use crate::file::ts::kind::TsNodeKind;
use crate::file::ts::node::NodeIndex;
use crate::rule::Rule;
use std::iter;

pub const RULE: Rule = Rule {
    id: "bind-page-actions-in-component",
    reason: Some("`action` reads the page from the context. An event handler runs with no owner, so the read throws there."),
};

const PROPERTY: &str = "actions";
const SUFFIX: &str = "Page";

pub fn diagnose(path: &Path, file: &ParsedTypeScriptFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    if in_tests(path, srcs) {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    for (member, node) in file.nodes.iter().enumerate() {
        let TsNodeKind::Member { object, property } = &node.kind else {
            continue;
        };
        if property != PROPERTY {
            continue;
        }
        let Some(page) = identifier_name(file, *object).filter(|name| name.ends_with(SUFFIX)) else {
            continue;
        };
        if is_component_constant(file, member) {
            continue;
        }
        diagnostics.push(Diagnostic::ian_project_lint(
            path,
            node.line,
            node.column,
            RULE,
            format!("`{page}.{PROPERTY}` is not a constant at the top of a component."),
            format!("Declare `const pageAction = {page}.{PROPERTY};` as a statement of the component body, and use the constant."),
        ));
    }
    diagnostics
}

/// The node at `member` is the full value of a `const` that is a direct statement of the body of a top-level function declaration.
fn is_component_constant(file: &ParsedTypeScriptFile, member: usize) -> bool {
    let mut ancestors = ancestors(file, member);
    let mut next = || ancestors.next().map(|ancestor| (ancestor, file.kind(ancestor)));
    if !matches!(next(), Some((_, TsNodeKind::Declarator { init: Some(init), .. })) if *init == member) {
        return false;
    }
    if !matches!(next(), Some((_, TsNodeKind::Variables { is_const: true, .. }))) {
        return false;
    }
    if !matches!(next(), Some((_, TsNodeKind::FunctionBody))) {
        return false;
    }
    if !matches!(next(), Some((_, TsNodeKind::Function(function))) if !function.is_arrow) {
        return false;
    }
    match next() {
        Some((0, _)) => true,
        Some((_, TsNodeKind::Export | TsNodeKind::ExportDefault)) => matches!(next(), Some((0, _))),
        _ => false,
    }
}

/// The nodes around the node at `index`: its parent first, the program last.
fn ancestors(file: &ParsedTypeScriptFile, index: NodeIndex) -> impl Iterator<Item = NodeIndex> {
    let parent = |child: NodeIndex| file.nodes.get(child)?.parent;
    iter::successors(parent(index), move |ancestor| parent(*ancestor))
}

/// The name, when the expression at `index` is a name.
fn identifier_name(file: &ParsedTypeScriptFile, index: NodeIndex) -> Option<&str> {
    let TsNodeKind::Identifier { name, .. } = file.kind(index) else {
        return None;
    };
    Some(name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostic::Diagnostic;
    use crate::rule::ts::tests::with_source;
    use std::path::Path;

    fn diagnostics(source: &str) -> Vec<Diagnostic> {
        with_source(Path::new("src/page/login/Main/index.tsx"), source, diagnose)
    }

    #[test]
    fn a_constant_at_the_top_of_a_component_passes() {
        let source = "\
export function Form() {
    const t = () => i18n.dict();
    const pageAction = loginPage.actions;
    const mainAction = mainPage.actions;
    const pageState = loginPage.state;
    return <button disabled={loginPage.loading} onClick={() => pageAction.submit(event.action)} />;
}
function Other() {
    const pageAction = loginPage.actions;
    return <button onClick={() => pageAction.reset()} />;
}
export default function Root() {
    const pageAction = loginPage.actions;
    return <Form />;
}
";
        assert!(diagnostics(source).is_empty());
    }

    #[test]
    fn a_read_in_a_handler_fails() {
        let source = "\
export function Field(props) {
    const setTerm = (term) => loginPage.actions.setTerm(term);
    return <input onInput={(event) => loginPage.actions.setField(event.currentTarget.value)} />;
}
";
        let found = diagnostics(source);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].line, 2);
        assert_eq!(found[0].column, 31);
        assert_eq!(found[0].rule.id, "bind-page-actions-in-component");
        assert_eq!(found[0].problem, "`loginPage.actions` is not a constant at the top of a component.");
        assert_eq!(
            found[0].fix.as_deref().unwrap_or_default(),
            "Declare `const pageAction = loginPage.actions;` as a statement of the component body, and use the constant."
        );
        assert_eq!(found[1].line, 3);
    }

    #[test]
    fn a_read_outside_the_top_of_a_component_fails() {
        let source = "\
const topAction = loginPage.actions;
export function Form() {
    let pageAction = loginPage.actions;
    if (ready) {
        const lateAction = loginPage.actions;
    }
    function helper() {
        const helperAction = loginPage.actions;
    }
    const {submit} = loginPage.actions;
    return <Form />;
}
";
        let lines: Vec<u32> = diagnostics(source).iter().map(|item| item.line).collect();
        assert_eq!(lines, [1, 3, 5, 8]);
    }
}
