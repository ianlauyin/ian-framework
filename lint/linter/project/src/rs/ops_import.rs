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
    for at in file.uses_of(&["crate", "ops"]) {
        diagnostics.push(Diagnostic::ian_lint(
            path,
            at.line as u32,
            at.column as u32 + 1,
            RULE,
            "A `crate::ops` path is outside the `ops` module.",
            "Move the code into the `ops` module, or move the shared item out of it.",
        ));
    }
    diagnostics
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::rs::tests::with_source;

    const SOURCE: &str = "\
use crate::ops::state::OpsState;
use crate::ops;
use crate::{db, ops as admin};

fn run() {
    let _ = crate::ops::router::router();
    assert!(crate::ops::ready());
}
";

    #[test]
    fn an_ops_path_outside_the_ops_module_fails() {
        for path in ["src/router.rs", "src/state.rs"] {
            let found = with_source(Path::new(path), SOURCE, diagnose);
            let lines: Vec<_> = found.iter().map(|item| item.line).collect();
            assert_eq!(lines, [1, 2, 3, 6, 7]);
            assert_eq!(found[0].rule.id, "ops-import");
            assert_eq!(found[0].problem, "A `crate::ops` path is outside the `ops` module.");
            assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Move the code into the `ops` module, or move the shared item out of it.");
        }
    }

    #[test]
    fn an_ops_path_in_an_allowed_file_passes() {
        for path in ["src/ops/router.rs", "src/ops.rs", "src/main.rs"] {
            assert!(with_source(Path::new(path), SOURCE, diagnose).is_empty());
        }
    }

    #[test]
    fn a_path_that_is_not_the_ops_module_passes() {
        let source = "\
use crate::db::ops;
use crate::options::Options;

fn run() {
    let _ = ops::run();
}
";
        assert!(with_source(Path::new("src/state.rs"), source, diagnose).is_empty());
    }
}
