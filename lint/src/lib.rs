pub mod args;
pub mod color;
pub mod config;
pub mod diagnostic;
pub mod file;
pub mod file_tree;
pub mod lint;
pub mod rule;
pub(crate) mod ruleset;

pub use config::Side;
use diagnostic::Diagnostic;
pub use lint::lint;

pub struct Report {
    pub diagnostics: Vec<Diagnostic>,
    pub failures: Vec<Failure>,
}

/// The linter did not run, or it cannot read or parse a file. It is not a lint error.
#[derive(Debug)]
pub struct Failure {
    pub output: String,
}
