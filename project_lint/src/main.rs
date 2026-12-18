#![allow(clippy::print_stdout, clippy::print_stderr, reason = "This program writes the lint report to the terminal.")]

use std::collections::BTreeMap;
use std::env;
use std::io::{IsTerminal as _, stderr, stdout};
use std::process::ExitCode;

use ian_project_lint::args;
use ian_project_lint::args::{LintCommand, USAGE};
use ian_project_lint::color::{DIM, GREEN, RED, YELLOW, paint};

/// Usage: `ian-project-lint [frontend|backend] [--] [root]`. The default root is the current folder.
/// Exit code: 0 for no errors, 1 for lint errors, 2 when a linter did not run correctly or this program cannot read or parse a file.
/// The output is text, not JSON: its reader is an AI agent, and text costs fewer tokens.
fn main() -> ExitCode {
    let out_color = stdout().is_terminal();
    let err_color = stderr().is_terminal();

    let command = match args::parse_args(env::args_os().skip(1)) {
        Ok(command) => command,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::from(2);
        }
    };
    let LintCommand::Check { root, side } = command else {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    };
    let report = match ian_project_lint::run_checks(&root, side) {
        Ok(report) => report,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::from(2);
        }
    };
    for diagnostic in &report.diagnostics {
        println!("{}", diagnostic.render(out_color));
    }
    let mut reason_by_rule = BTreeMap::new();
    for diagnostic in &report.diagnostics {
        if let Some(reason) = diagnostic.rule.reason {
            reason_by_rule.insert(diagnostic.rule.id, (diagnostic.linter, reason));
        }
    }
    if !reason_by_rule.is_empty() {
        println!("\n{}", paint("why each rule exists:", out_color.then_some(GREEN)));
    }
    for (id, (linter, reason)) in reason_by_rule {
        println!("{} {reason}", paint(&format!("{linter}/{id}:"), out_color.then_some(RED)));
    }
    for failure in &report.failures {
        let title = paint(&format!("{} did not run correctly. This is not a lint error.", failure.linter), err_color.then_some(YELLOW));
        eprintln!("{title} {}\n{}", paint("Its output:", err_color.then_some(DIM)), failure.output);
    }

    let has_errors = !report.diagnostics.is_empty();
    if has_errors {
        eprintln!("{}", paint("lint failed. Correct each error, then run the command again.", err_color.then_some(RED)));
    }
    if !report.failures.is_empty() {
        ExitCode::from(2)
    } else if has_errors {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
