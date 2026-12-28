use std::path::Path;
use std::process::ExitCode;

use ian_lint_core::LintConfig;
use ian_lint_framework_rs::rule::RULES;

fn main() -> ExitCode {
    let config = LintConfig { fe: None, be: Some(Path::new(".")) };
    ian_lint_core::run(&RULES, &config)
}
