use std::path::Path;

use oxc_ast::ast::Expression;
use oxc_ast::ast::ObjectMethodKind;
use oxc_ast::ast::ObjectPropertyKind;

use crate::diagnostic::Diagnostic;
use crate::file::ts::Const;
use crate::file::ts::TsFile;
use crate::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "function-in-object",
    reason: Some("One form for a group of functions: a class."),
};

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    if !path.starts_with("src") {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    for Const { id, value, .. } in file.consts() {
        let Expression::ObjectExpression(object) = value.get_inner_expression() else { continue };
        if !object.properties.iter().any(is_function) {
            continue;
        }
        let name = id.name.as_str();
        let (line, column) = file.position(id.span.start);
        let problem = format!("`{name}` is an object with a function.");
        let fix = format!("Write `class {name}` with `static` members.");
        diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
    }
    diagnostics
}

/// A method (`open() {}`) or a property with a function value (`open: () => {}`). A spread is not a function.
fn is_function(property: &ObjectPropertyKind) -> bool {
    match property {
        ObjectPropertyKind::ObjectProperty(property) => matches!(property.value.without_parentheses(), Expression::FunctionExpression(_) | Expression::ArrowFunctionExpression(_)),
        ObjectPropertyKind::MethodProperty(method) => method.kind == ObjectMethodKind::Method,
        ObjectPropertyKind::SpreadProperty(_) => false,
    }
}
