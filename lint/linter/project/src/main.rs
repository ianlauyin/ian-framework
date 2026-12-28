use std::path::Path;
use std::process::ExitCode;

use ian_lint::rule::RULES;
use ian_lint_core::LintConfig;

fn main() -> ExitCode {
    let config = LintConfig {
        fe: Some(Path::new("frontend")),
        be: Some(Path::new("backend")),
    };
    ian_lint_core::run(&RULES, &config)
}
