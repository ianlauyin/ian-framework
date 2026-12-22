use std::path::Path;

use oxc_ast::AstKind;
use oxc_ast::ast::ClassElement;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::file::ts::ext::ClassElementExt as _;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "private-method-last",
    reason: Some("A public method below a private method is hard to find."),
};

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    if !path.starts_with("src") {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    for node in file.semantic.nodes().iter() {
        let AstKind::ClassBody(body) = node.kind() else { continue };
        let mut first_private = None;
        for member in &body.body {
            let ClassElement::MethodDefinition(method) = member else { continue };
            let name = file.property_name(&method.key).unwrap_or_default();
            if member.is_private() {
                first_private.get_or_insert(name);
                continue;
            }
            let Some(private) = first_private else { continue };
            let (line, column) = file.position(method.span.start);
            let problem = format!("The method `{name}` is after the private method `{private}`.");
            let fix = format!("Move `{name}` above `{private}`.");
            diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
            break;
        }
    }
    diagnostics
}
