//! Biome and Stylelint. This program starts each one as a child process.

pub mod biome;
pub mod stylelint;

use std::fs;
use std::path::Path;
use std::process::Command;

use crate::LinterRunFailure;
use crate::diagnostic::{Diagnostic, Linter};

/// Runs the program `name` in the folder `dir`. The program is in `node_modules/.bin` of `dir` or of a folder above
/// it. `parse` gets its stdout and its stderr.
/// A tool that exits with an error and gives no diagnostic is also a failure: the error must not be lost.
fn run_external_linter(
    linter: Linter,
    name: &str,
    args: &[&str],
    dir: &Path,
    parse: impl FnOnce(&str, &str) -> Result<Vec<Diagnostic>, LinterRunFailure>,
) -> Result<Vec<Diagnostic>, LinterRunFailure> {
    let absolute = fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
    let program = absolute.ancestors().map(|folder| folder.join("node_modules/.bin").join(name)).find(|program| program.exists());
    let output = Command::new(program.as_deref().unwrap_or_else(|| Path::new(name)))
        .args(args)
        .current_dir(dir)
        .output()
        .map_err(|error| LinterRunFailure {
            linter,
            output: format!("`{name}` did not start: {error}. Run `pnpm install` in `{}`.", dir.display()),
        })?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let raw = format!("{stderr}{stdout}");
    match parse(&stdout, &stderr) {
        Ok(diagnostics) if output.status.success() || !diagnostics.is_empty() => Ok(diagnostics),
        Ok(_) => Err(LinterRunFailure {
            linter,
            output: raw.trim().to_owned(),
        }),
        Err(failure) => Err(LinterRunFailure {
            linter,
            output: format!("{}\n{}", failure.output, raw.trim()),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    use crate::diagnostic::Linter;

    #[test]
    fn text_that_is_not_the_json_of_the_tool_is_a_parse_error() {
        let stylelint_failures = ["Error: ENOENT: no such file or directory", "", "{}"].map(|text| stylelint::parse_diagnostics(text, Path::new(".")).unwrap_err());
        let biome_failures = ["configuration: Biome exited because the configuration resulted in errors.", "[]"].map(|text| biome::parse_diagnostics(text).unwrap_err());
        assert!(
            stylelint_failures
                .iter()
                .all(|failure| failure.linter == Linter::Stylelint && failure.output.starts_with("output parse error: "))
        );
        assert!(
            biome_failures
                .iter()
                .all(|failure| failure.linter == Linter::Biome && failure.output.starts_with("output parse error: "))
        );
        assert_eq!(stylelint_failures[2].output, "output parse error: the JSON is not an array of file results");
        assert_eq!(biome_failures[1].output, "output parse error: the JSON has no `diagnostics` array");
    }

    #[test]
    fn tools_do_not_run_with_no_frontend_package() {
        let root = Path::new("/no/such/folder");
        assert!(biome::run(root, &[]).unwrap().is_empty());
        assert!(stylelint::run(root, &[], &[]).unwrap().is_empty());
    }
}
