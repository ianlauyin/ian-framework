use std::path::Path;

use oxc_ast::AstKind;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "type-assertion",
    reason: Some("`<Type>value` is not valid in a `.tsx` file, and one form makes a search find all assertions."),
};

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    if !path.starts_with("src") {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    for node in file.semantic.nodes().iter() {
        let AstKind::TSTypeAssertion(assertion) = node.kind() else { continue };
        let (line, column) = file.position(assertion.span.start);
        let problem = "The type assertion uses `<Type>value`.";
        let fix = "Use `value as Type`.";
        diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
    }
    diagnostics
}
