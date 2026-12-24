use std::path::Path;
use std::process::ExitCode;

use ian_lint_core::LintConfig;

fn main() -> ExitCode {
    let config = LintConfig { fe: Some(Path::new(".")), be: None };
    ian_lint_core::run(&ian_lint_framework_fe::RULES, &config)
}
