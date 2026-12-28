use std::path::Path;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::case::Case;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::file::ts::constant::Const;
use ian_lint_core::file::ts::ext::ExpressionExt as _;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "top-level-name-case",
    reason: Some("The case of a top-level name tells its kind, so a reader knows the kind from each use of the name."),
};

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    if !path.starts_with("src") {
        return Vec::new();
    }
    let mut diagnostics = diagnose_consts(path, file);
    diagnostics.extend(diagnose_functions(path, file));
    diagnostics
}

fn diagnose_consts(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for Const { id, value, .. } in file.consts() {
        // `no-assigned-function` reports a function in a `const`.
        if value.is_function_value() {
            continue;
        }
        let name = id.name.as_str();
        let case = Case::AllUpper;
        if case.matches(name) {
            continue;
        }
        let (line, column) = file.position(id.span.start);
        let problem = format!("The constant `{name}` is not {}.", case.label());
        let fix = format!("Rename it to `{}`, and update its uses.", case.convert(name));
        diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
    }
    diagnostics
}

fn diagnose_functions(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    let in_decorator_folder = path.parent().is_some_and(|folder| folder.iter().any(|part| part == "decorator"));
    let mut diagnostics = Vec::new();
    for (_, function) in file.functions() {
        let Some(id) = &function.id else { continue };
        let name = id.name.as_str();
        // `component-signature` makes each component declare the return type `JSX.Element`.
        let (case, kind) = if file.is_component(function) {
            (Case::Pascal, "component")
        } else if in_decorator_folder {
            (Case::Pascal, "decorator")
        } else {
            (Case::Camel, "function")
        };
        if case.matches(name) {
            continue;
        }
        let (line, column) = file.position(id.span.start);
        let problem = format!("The {kind} `{name}` is not {}.", case.label());
        let fix = format!("Rename it to `{}`, and update its uses.", case.convert(name));
        diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
    }
    diagnostics
}
