use std::process::ExitCode;

fn main() -> ExitCode {
    ian_lint_core::run(&ian_lint_framework_rs::RULES)
}
