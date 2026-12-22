use std::path::Path;

use oxc_ast::AstKind;
use oxc_ast::ast::{Argument, BinaryOperator, Expression};

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "round-scale",
    reason: Some("A floating-point error changes `1.13` to `1.12`, so the UI can show less than the server value."),
};

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    if !path.starts_with("src") {
        return diagnostics;
    }
    let text = |expression: &Expression| file.text(expression.without_parentheses());
    for node in file.semantic.nodes().iter() {
        if let AstKind::BinaryExpression(division) = node.kind()
            && division.operator == BinaryOperator::Division
            && let Expression::CallExpression(call) = division.left.without_parentheses()
            && let Expression::StaticMemberExpression(callee) = &call.callee
            && matches!(&callee.object, Expression::Identifier(object) if object.name == "Math")
            && let method @ ("floor" | "trunc" | "round") = callee.property.name.as_str()
            && let Some(Expression::BinaryExpression(product)) = call.arguments.first().and_then(Argument::as_expression).map(Expression::without_parentheses)
            && product.operator == BinaryOperator::Multiplication
            && let scale = text(&division.right)
            && (text(&product.left) == scale || text(&product.right) == scale)
        {
            let (line, column) = file.position(division.span.start);
            let problem = format!("`Math.{method}(value * {scale}) / {scale}` can give a result that is one unit too low.");
            let fix = "Round in one function of the project that removes the floating-point error before it rounds, and call that function here.";
            diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
        }
    }
    diagnostics
}
