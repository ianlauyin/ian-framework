use std::path::Path;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::rs::RsFile;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "config-access",
    reason: Some("The app reads its settings only in `config.rs` and `log_config.rs`, and only through the framework."),
};

const CONFIG_FILES: [&str; 2] = ["src/config.rs", "src/log_config.rs"];
const FRAMEWORK_APIS: [&[&str]; 5] = [
    &["ian_framework_rs", "env"],
    &["ian_framework_rs", "config"],
    &["ian_framework_rs", "gcp", "SecretManager"],
    &["ian_framework_rs", "gcp", "secret_manager"],
    // After `use ian_framework_rs::gcp`.
    &["gcp", "SecretManager"],
];

pub fn diagnose(path: &Path, file: &RsFile) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for at in file.uses_of(&["std", "env"]) {
        diagnostics.push(Diagnostic::ian_lint(
            path,
            at.line as u32,
            at.column as u32 + 1,
            RULE,
            "`std::env` is used.",
            "Read the value in `config.rs` with the framework and pass the value to the caller.",
        ));
    }
    if CONFIG_FILES.iter().any(|allowed| path == Path::new(allowed)) {
        return diagnostics;
    }
    for api in FRAMEWORK_APIS {
        for at in file.uses_of(api) {
            diagnostics.push(Diagnostic::ian_lint(
                path,
                at.line as u32,
                at.column as u32 + 1,
                RULE,
                format!("`{}` is used outside `config.rs` and `log_config.rs`.", api.join("::")),
                "Read the value in `config.rs` and pass the value to the caller.",
            ));
        }
    }
    diagnostics
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::rs::tests::with_source;

    const FRAMEWORK: &str = "\
use ian_framework_rs::env;
use ian_framework_rs::config::{Config, load_config};
use ian_framework_rs::gcp::SecretManager;
use ian_framework_rs::gcp::secret_manager::SECRET_ID_INVALID;

fn load() {
    let _ = gcp::SecretManager::shared();
}
";

    #[test]
    fn std_env_in_each_file_fails() {
        for path in ["src/app.rs", "src/config.rs", "src/log_config.rs", "src/env.rs"] {
            let found = with_source(Path::new(path), "use std::env;\n", diagnose);
            assert_eq!(found.len(), 1, "{path}");
            assert_eq!(found[0].rule, RULE);
            assert_eq!(found[0].problem, "`std::env` is used.");
        }
    }

    #[test]
    fn a_framework_api_in_a_config_file_passes() {
        for path in CONFIG_FILES {
            assert!(with_source(Path::new(path), FRAMEWORK, diagnose).is_empty());
        }
    }

    #[test]
    fn a_framework_api_in_each_other_file_fails() {
        for path in ["src/app.rs", "src/db/config.rs"] {
            let found = with_source(Path::new(path), FRAMEWORK, diagnose);
            let lines: Vec<_> = found.iter().map(|item| item.line).collect();
            assert_eq!(lines, [1, 2, 3, 4, 7]);
            assert_eq!(found[1].problem, "`ian_framework_rs::config` is used outside `config.rs` and `log_config.rs`.");
        }
    }

    #[test]
    fn a_different_import_passes() {
        let source = "use ian_framework_rs::gcp::storage::GcsClient;\nuse crate::config::Config;\nuse std::fs;\n";
        assert!(with_source(Path::new("src/app.rs"), source, diagnose).is_empty());
    }
}
