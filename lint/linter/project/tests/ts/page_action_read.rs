use std::path::Path;

use ian_lint::rule::ts::page_action_read::diagnose;
use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::ts::TsFile;

fn diagnostics(source: &str) -> Vec<Diagnostic> {
    diagnostics_at("src/page/login/Main/index.tsx", source)
}

fn diagnostics_at(path: &str, source: &str) -> Vec<Diagnostic> {
    let path = Path::new(path);
    diagnose(path, &TsFile::parse(path, source).unwrap())
}

#[test]
fn only_a_tsx_file_in_the_page_folder_is_checked() {
    let source = "const topAction = loginPage.action;\n";
    assert_eq!(diagnostics_at("src/page/login/Main/index.tsx", source).len(), 1);
    assert!(diagnostics_at("src/page/login/context.ts", source).is_empty());
    assert!(diagnostics_at("src/Version/index.tsx", source).is_empty());
    assert!(diagnostics_at("test/page/login.tsx", source).is_empty());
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
    assert_eq!(found[0].rule.id, "page-action-read");
    assert_eq!(found[0].problem, "`loginPage.action` is read outside a constant at the top of a component.");
    assert_eq!(
        found[0].fix.as_deref().unwrap_or_default(),
        "Declare `const pageAction = loginPage.action;` directly in the component body, and use `pageAction`."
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
