use std::path::Path;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::rs::RsFile;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "env-access",
    reason: Some("One module reads the process environment, so each env value gets the same checks."),
};

pub fn diagnose(path: &Path, file: &RsFile) -> Vec<Diagnostic> {
    if path == Path::new("src/env.rs") || path.starts_with("tests") {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    for (line, column) in file.uses_of(&["std", "env"]) {
        diagnostics.push(Diagnostic::ian_lint(
            path,
            line,
            column,
            RULE,
            "`std::env` is used outside `src/env.rs`.",
            "Use the functions of `crate::env`.",
        ));
    }
    diagnostics
}
