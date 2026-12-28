use std::path::Path;

use oxc_ast::ast::ClassElement;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::file::ts::ext::ClassElementExt as _;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "class-method-order",
    reason: Some("One order in each class makes a method easy to find."),
};

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    if !path.starts_with("src") {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    for body in file.class_bodies() {
        let mut previous = None;
        for member in &body.body {
            let ClassElement::MethodDefinition(method) = member else { continue };
            let rank = if method.kind.is_constructor() {
                0
            } else if method.r#override {
                1
            } else if !member.is_private() {
                2
            } else {
                3
            };
            let name = file.text(&method.key);
            if let Some((previous_rank, previous_name)) = previous
                && rank < previous_rank
            {
                let (line, column) = file.position(method.span.start);
                let problem = format!("The method `{name}` is below `{previous_name}`.");
                let fix = "Use this order: constructor, override methods, other methods, private methods.";
                diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
                break;
            }
            previous = Some((rank, name));
        }
    }
    diagnostics
}
