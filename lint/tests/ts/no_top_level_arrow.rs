use std::path::Path;

use crate::support::with_source;
use ian_lint::diagnostic::Diagnostic;
use ian_lint::rule::ts::no_top_level_arrow::diagnose;

fn diagnostics(source: &str) -> Vec<Diagnostic> {
    with_source(Path::new("src/a.ts"), source, diagnose)
}

#[test]
fn a_function_declaration_passes() {
    let source = "\
export function a(): void {}
function b(): void {
    const inner = () => 1;
    inner();
}
const list = [1].map(item => item);
const helper = function () {};
const options = {run: () => 1};
class C {
    run = () => {};
}
export default function () {}
const initialState = (): State => ({});
const initialStore = (): Store => ({});
";
    assert!(diagnostics(source).is_empty());
}

#[test]
fn a_top_level_arrow_function_fails() {
    let source = "\
const a = () => 1;
export const b = async (): Promise<void> => {};
let c: Handler = (() => {}), d = 1;
export default () => 1;
";
    let found = diagnostics(source);
    let problems: Vec<_> = found.iter().map(|item| item.problem.as_str()).collect();
    assert_eq!(
        problems,
        [
            "`a` is an arrow function.",
            "`b` is an arrow function.",
            "`c` is an arrow function.",
            "The default export is an arrow function.",
        ]
    );
    let lines: Vec<_> = found.iter().map(|item| item.line).collect();
    assert_eq!(lines, [1, 2, 3, 4]);
    assert_eq!(found[0].rule.id, "no-top-level-arrow");
    assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Write a `function` declaration.");
}
