use std::path::Path;

use oxc_ast::ast::Expression;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::case::Case;
use ian_lint_core::file::ts::{Const, TsFile};
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "function-form",
    reason: Some("One form for all top-level functions. The return type and the case of the name tell a component from a different function."),
};

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    diagnose_with(path, file, &[])
}

/// `permitted` has the names of the `const` functions that a linter permits, because a different rule of that linter
/// makes the name a `const`.
pub fn diagnose_with(path: &Path, file: &TsFile, permitted: &[&str]) -> Vec<Diagnostic> {
    if !path.starts_with("src") {
        return Vec::new();
    }
    let mut diagnostics = diagnose_form(path, file, permitted);
    diagnostics.extend(diagnose_case(path, file));
    diagnostics
}

fn diagnose_form(path: &Path, file: &TsFile, permitted: &[&str]) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for Const { id, value, .. } in file.consts() {
        if !matches!(value.without_parentheses(), Expression::ArrowFunctionExpression(_) | Expression::FunctionExpression(_)) {
            continue;
        }
        let name = id.name.as_str();
        if permitted.contains(&name) {
            continue;
        }
        let (line, column) = file.position(id.span.start);
        let problem = format!("`{name}` is a `const` function.");
        let fix = format!("Write `function {name}() {{}}`.");
        diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
    }
    diagnostics
}

/// A component and a decorator are `PascalCase`. A different function is `camelCase`.
fn diagnose_case(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    let in_decorator_folder = path.parent().is_some_and(|folder| folder.iter().any(|part| part == "decorator"));
    let mut diagnostics = Vec::new();
    for (_, function) in file.functions() {
        let Some(id) = &function.id else { continue };
        let name = id.name.as_str();
        let (line, column) = file.position(id.span.start);
        let return_type = file.return_type(function);

        // With no return type in a `.tsx` file, the function can be a component: the case is not known.
        if file.is_tsx && return_type.is_none() {
            continue;
        }
        let is_component = matches!(return_type, Some("JSX.Element" | "JSXElement"));
        let is_decorator = in_decorator_folder;

        if is_component && !Case::Pascal.matches(name) {
            let problem = format!("Component `{name}` is not `PascalCase`.");
            let fix = format!("Rename it to `{}`.", Case::Pascal.convert(name));
            diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
        }

        if is_decorator && !Case::Pascal.matches(name) {
            let problem = format!("Decorator `{name}` is not `PascalCase`.");
            let fix = format!("Rename it to `{}`.", Case::Pascal.convert(name));
            diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
        }

        if !is_component && !is_decorator && !Case::Camel.matches(name) {
            let problem = format!("Function `{name}` is not `camelCase`.");
            let fix = format!("Rename it to `{}`.", Case::Camel.convert(name));
            diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
        }
    }
    diagnostics
}
