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
    for (line, column) in file.uses_of(&["std", "env"]) {
        diagnostics.push(Diagnostic::ian_lint(
            path,
            line,
            column,
            RULE,
            "`std::env` is used.",
            "Read the value in `config.rs` with the framework and pass the value to the caller.",
        ));
    }
    if CONFIG_FILES.iter().any(|allowed| path == Path::new(allowed)) {
        return diagnostics;
    }
    for api in FRAMEWORK_APIS {
        for (line, column) in file.uses_of(api) {
            diagnostics.push(Diagnostic::ian_lint(
                path,
                line,
                column,
                RULE,
                format!("`{}` is used outside `config.rs` and `log_config.rs`.", api.join("::")),
                "Read the value in `config.rs` and pass the value to the caller.",
            ));
        }
    }
    diagnostics
}
