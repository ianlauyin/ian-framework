use std::collections::BTreeMap;
use std::env;
use std::io::IsTerminal as _;
use std::io::stderr;
use std::io::stdout;
use std::path::PathBuf;
use std::process::ExitCode;

use crate::color::GREEN;
use crate::color::RED;
use crate::color::paint;
use crate::lint::config::LintConfig;
use crate::lint::lint;
use crate::lint::rule::Rules;

/// The program of a linter.
///
/// Usage: `<linter> [root]`. The default root is the current folder. `config` gives the frontend and the backend of the root.
/// Exit code: 0 for no errors, 1 for lint errors, 2 when a linter did not run correctly or this program cannot read or parse a file.
/// The output is text, not JSON: its reader is an AI agent, and text costs fewer tokens.
#[allow(clippy::print_stdout, clippy::print_stderr, reason = "This program writes the lint report to the terminal.")]
pub fn run(extended: &Rules, config: &LintConfig) -> ExitCode {
    let root = env::args_os().nth(1).map_or_else(|| PathBuf::from("."), PathBuf::from);
    let out_color = stdout().is_terminal();
    let err_color = stderr().is_terminal();

    let diagnostics = match lint(&root, extended, config) {
        Ok(diagnostics) => diagnostics,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::from(2);
        }
    };
    for diagnostic in &diagnostics {
        println!("{}", diagnostic.render(out_color));
    }
    let mut reason_by_rule = BTreeMap::new();
    for diagnostic in &diagnostics {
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
    if diagnostics.is_empty() {
        return ExitCode::SUCCESS;
    }
    eprintln!("{}", paint("lint failed. Correct each error, then run the command again.", err_color.then_some(RED)));
    ExitCode::FAILURE
}
