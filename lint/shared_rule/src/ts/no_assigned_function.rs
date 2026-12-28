use std::path::Path;

use oxc_ast::ast::ClassElement;
use oxc_ast::ast::Expression;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::file::ts::constant::Const;
use ian_lint_core::file::ts::ext::ExpressionExt as _;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "no-assigned-function",
    reason: Some(
        "The rules for functions and components read only function declarations. They do not find a function in a `const`. An arrow function property is not on the prototype, so a subclass cannot override it and call `super`.",
    ),
};

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    if !path.starts_with("src") {
        return Vec::new();
    }
    let mut diagnostics = diagnose_consts(path, file);
    diagnostics.extend(diagnose_class_properties(path, file));
    diagnostics
}

fn diagnose_consts(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for Const { id, value, .. } in file.consts() {
        let name = id.name.as_str();
        if !value.is_function_value() {
            continue;
        }
        let (line, column) = file.position(id.span.start);
        let problem = format!("`{name}` is a top-level `const` with a function as its value.");
        let fix = format!("Write it as a function declaration: `function {name}(...) {{...}}`.");
        diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
    }
    diagnostics
}

fn diagnose_class_properties(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for body in file.class_bodies() {
        for member in &body.body {
            let ClassElement::PropertyDefinition(property) = member else { continue };
            let value = property.value.as_ref().map(Expression::without_parentheses);
            if !matches!(value, Some(Expression::ArrowFunctionExpression(_))) {
                continue;
            }
            let name = file.text(&property.key);
            let (line, column) = file.position(property.span.start);
            let problem = format!("`{name}` is a class property with an arrow function as its value.");
            diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, "Write it as a class method."));
        }
    }
    diagnostics
}
