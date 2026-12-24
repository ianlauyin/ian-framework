//! Biome and Stylelint. This program starts each one as a child process.

pub mod biome;
pub mod stylelint;

use std::path::Path;
use std::path::PathBuf;

use crate::diagnostic::Diagnostic;

pub type LinterResult = Result<Vec<Diagnostic>, String>;

/// The program `name` in `node_modules/.bin` of `root` or of a folder above it. `root` is an absolute path.
fn program(root: &Path, name: &str) -> PathBuf {
    let programs = root.ancestors().map(|folder| folder.join("node_modules/.bin").join(name));
    programs.into_iter().find(|program| program.exists()).unwrap_or_else(|| PathBuf::from(name))
}
