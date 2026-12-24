use std::path::Path;

use oxc_ast::ast::Expression;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::case::Case;
use ian_lint_core::file::ts::Const;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "const-name",
    reason: Some("The case of a top-level `const` tells that it is a value."),
};

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    if !path.starts_with("src") {
        return diagnostics;
    }
    for Const { id, value, .. } in file.consts() {
        if matches!(value.get_inner_expression(), Expression::FunctionExpression(_) | Expression::ArrowFunctionExpression(_)) {
            continue;
        }
        let name = id.name.as_str();
        if Case::AllUpper.matches(name) {
            continue;
        }
        let (line, column) = file.position(id.span.start);
        let problem = format!("`{name}` is a top-level `const` value, but is not {}.", Case::AllUpper.label());
        let fix = format!("Rename it to `{}`, and update its uses.", Case::AllUpper.convert(name));
        diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
    }
    diagnostics
}
