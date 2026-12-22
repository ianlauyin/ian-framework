use std::process::ExitCode;

fn main() -> ExitCode {
    ian_lint_core::main(ian_lint_framework_rs::check)
}
