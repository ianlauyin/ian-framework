use std::path::Path;
use std::process::ExitCode;

use ian_lint_core::LintConfig;
use ian_lint_framework_fe::rule::RULES;

fn main() -> ExitCode {
    let config = LintConfig { fe: Some(Path::new(".")), be: None };
    ian_lint_core::run(&RULES, &config)
}
