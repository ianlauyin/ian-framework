pub mod args;
pub mod color;
pub mod config;
pub mod diagnostic;
pub mod file;
pub mod file_tree;
pub mod lint;
pub mod rule;
pub mod tool;

pub use config::Side;
use diagnostic::{Diagnostic, Linter};
pub use lint::lint;

pub struct Report {
    pub diagnostics: Vec<Diagnostic>,
    pub failures: Vec<Failure>,
}

/// A linter that did not run, or that gave output that this program cannot read. It is not a lint error.
#[derive(Debug)]
pub struct Failure {
    pub linter: Linter,
    /// The raw output of the linter, or the reason that it did not start.
    pub output: String,
}
