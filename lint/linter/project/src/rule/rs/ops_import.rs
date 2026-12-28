use std::path::Path;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::rs::RsFile;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "ops-import",
    reason: Some("Only the ops router uses the code in the `ops` module."),
};

pub fn diagnose(path: &Path, file: &RsFile) -> Vec<Diagnostic> {
    if path.starts_with("src/ops") || path == Path::new("src/ops.rs") || path == Path::new("src/main.rs") {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    for (line, column) in file.uses_of(&["crate", "ops"]) {
        diagnostics.push(Diagnostic::ian_lint(
            path,
            line,
            column,
            RULE,
            "A `crate::ops` path is outside the `ops` module.",
            "Move the code into the `ops` module, or move the shared item out of it.",
        ));
    }
    diagnostics
}
