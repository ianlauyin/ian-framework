//! Biome and Stylelint. This program starts each one as a child process.

pub mod biome;
pub mod stylelint;

use std::fs;
use std::path::Path;
use std::process::Command;

use crate::Failure;
use crate::diagnostic::{Diagnostic, Linter};

/// Runs the program `name` in the folder `dir`. The program is in `node_modules/.bin` of `dir` or of a folder above
/// it. `parse` gets its stdout and its stderr.
/// A tool that exits with an error and gives no diagnostic is also a failure: the error must not be lost.
fn run(linter: Linter, name: &str, args: &[&str], dir: &Path, parse: impl FnOnce(&str, &str) -> Result<Vec<Diagnostic>, Failure>) -> Result<Vec<Diagnostic>, Failure> {
    let absolute = fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
    let program = absolute.ancestors().map(|folder| folder.join("node_modules/.bin").join(name)).find(|program| program.exists());
    let output = Command::new(program.as_deref().unwrap_or_else(|| Path::new(name)))
        .args(args)
        .current_dir(dir)
        .output()
        .map_err(|error| Failure {
            linter,
            output: format!("`{name}` did not start: {error}. Run `pnpm install` in `{}`.", dir.display()),
        })?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let raw = format!("{stderr}{stdout}");
    match parse(&stdout, &stderr) {
        Ok(diagnostics) if output.status.success() || !diagnostics.is_empty() => Ok(diagnostics),
        Ok(_) => Err(Failure {
            linter,
            output: raw.trim().to_owned(),
        }),
        Err(failure) => Err(Failure {
            linter,
            output: format!("{}\n{}", failure.output, raw.trim()),
        }),
    }
}
