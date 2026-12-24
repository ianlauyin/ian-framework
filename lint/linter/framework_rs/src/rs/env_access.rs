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
    for at in file.uses_of(&["std", "env"]) {
        diagnostics.push(Diagnostic::ian_lint(
            path,
            at.line as u32,
            at.column as u32 + 1,
            RULE,
            "`std::env` is used outside `src/env.rs`.",
            "Use the functions of `crate::env`.",
        ));
    }
    diagnostics
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::rs::tests::with_source;

    const SOURCE: &str = "\
use std::env;

fn load() {
    let _ = std::env::var(name());
}
";

    #[test]
    fn std_env_in_env_rs_and_in_tests_passes() {
        for path in ["src/env.rs", "tests/redis.rs", "tests/db/postgres.rs"] {
            assert!(with_source(Path::new(path), SOURCE, diagnose).is_empty(), "{path}");
        }
    }

    #[test]
    fn std_env_in_each_other_src_file_fails() {
        for path in ["src/app.rs", "src/config.rs", "src/gcp/env.rs"] {
            let found = with_source(Path::new(path), SOURCE, diagnose);
            let lines: Vec<_> = found.iter().map(|item| item.line).collect();
            assert_eq!(lines, [1, 4]);
            assert!(found.iter().all(|item| item.rule == RULE));
        }
    }

    #[test]
    fn the_env_helpers_in_each_file_pass() {
        let source = "use crate::env;\n\nfn load() {\n    let _ = env::optional(\"GOOGLE_CLOUD_PROJECT\");\n}\n";
        assert!(with_source(Path::new("src/gcp/project.rs"), source, diagnose).is_empty());
    }
}
