pub mod args;
pub mod color;
pub mod config;
pub mod diagnostic;
pub mod external_linter;
pub mod file;
pub mod file_tree;
pub mod rule;
pub mod runner;

pub use config::CheckScope;
use diagnostic::{Diagnostic, Linter};
pub use runner::run_checks;

pub struct LintReport {
    pub diagnostics: Vec<Diagnostic>,
    pub failures: Vec<LinterRunFailure>,
}

/// A linter that did not run, or that gave output that this program cannot read. It is not a lint error.
#[derive(Debug)]
pub struct LinterRunFailure {
    pub linter: Linter,
    /// The raw output of the linter, or the reason that it did not start.
    pub output: String,
}
