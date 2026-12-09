use std::collections::BTreeMap;
use std::env;
use std::io::{IsTerminal as _, Write as _, stderr, stdout};
use std::process::ExitCode;

use ian_lint::args::{Command, USAGE};
use ian_lint::color::{DIM, GREEN, RED, YELLOW, paint};
use ian_lint::{Failure, Report, args};

fn main() -> ExitCode {
    let mut out = stdout().lock();
    let mut err = stderr().lock();
    let out_color = use_color(out.is_terminal());
    let err_color = use_color(err.is_terminal());
    let report = match args::parse(env::args_os().skip(1)) {
        Ok(Command::Help) => {
            let _ = writeln!(out, "{USAGE}");
            return ExitCode::SUCCESS;
        }
        Ok(Command::Check { root, side }) => ian_lint::lint(&root, side),
        Err(output) => Report {
            diagnostics: Vec::new(),
            failures: vec![Failure { output }],
        },
    };
    for diagnostic in &report.diagnostics {
        let _ = writeln!(out, "{}\n", diagnostic.render(out_color));
    }
    let reason_by_rule: BTreeMap<_, _> = report
        .diagnostics
        .iter()
        .map(|diagnostic| (diagnostic.rule.id, diagnostic.rule.reason))
        .collect();
    if !reason_by_rule.is_empty() {
        let _ = writeln!(
            out,
            "{}",
            paint("why each rule exists:", out_color.then_some(GREEN))
        );
    }
    for (id, reason) in reason_by_rule {
        let _ = writeln!(
            out,
            "{} {reason}",
            paint(&format!("ian-lint/{id}:"), out_color.then_some(RED))
        );
    }
    for failure in &report.failures {
        let title = paint(
            "ian-lint did not run correctly. This is not a lint error.",
            err_color.then_some(YELLOW),
        );
        let _ = writeln!(
            err,
            "{title} {}\n{}",
            paint("Its output:", err_color.then_some(DIM)),
            failure.output
        );
    }

    let has_errors = !report.diagnostics.is_empty();
    if has_errors {
        let _ = writeln!(
            err,
            "{}",
            paint(
                "lint failed. Correct each error, then run the command again.",
                err_color.then_some(RED)
            )
        );
    }
    if !report.failures.is_empty() {
        ExitCode::from(2)
    } else if has_errors {
        ExitCode::FAILURE
    } else {
        let _ = writeln!(out, "{}", paint("lint okay", out_color.then_some(GREEN)));
        ExitCode::SUCCESS
    }
}

fn use_color(is_terminal: bool) -> bool {
    let set = |name: &str| env::var(name).is_ok_and(|value| !value.is_empty() && value != "0");
    if env::var_os("NO_COLOR").is_some_and(|value| !value.is_empty()) {
        return false;
    }
    set("FORCE_COLOR") || is_terminal
}
