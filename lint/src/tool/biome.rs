//! Biome lints the TS files. Its configuration is the `biome.json` of the frontend project.

use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::Failure;
use crate::diagnostic::{Diagnostic, Linter};

const ARGS: [&str; 6] = ["check", "--formatter-enabled=false", "--reporter=json", "--max-diagnostics=none", "--error-on-warnings", "."];

/// Runs Biome in each package folder of the frontend. Each path of `packages` is relative to `root`.
pub fn run(root: &Path, packages: &[PathBuf]) -> Result<Vec<Diagnostic>, Failure> {
    let mut diagnostics = Vec::new();
    for package in packages {
        let found = super::run(Linter::Biome, "biome", &ARGS, &root.join(package), |stdout, _| parse(stdout))?;
        diagnostics.extend(found.into_iter().map(|diagnostic| Diagnostic {
            path: package.join(&diagnostic.path),
            ..diagnostic
        }));
    }
    Ok(diagnostics)
}

/// Reads the output of `--reporter=json`. Each item is an error: the severities `warning` and `info` are not different.
pub fn parse(text: &str) -> Result<Vec<Diagnostic>, Failure> {
    let json: Value = serde_json::from_str(text.trim()).map_err(|error| Failure {
        linter: Linter::Biome,
        output: format!("output parse error: {error}"),
    })?;
    let items = json.get("diagnostics").and_then(Value::as_array).ok_or_else(|| Failure {
        linter: Linter::Biome,
        output: "output parse error: the JSON has no `diagnostics` array".to_owned(),
    })?;
    let mut diagnostics = Vec::new();
    for item in items {
        let location = &item["location"];
        // Biome gives a path relative to the package folder. An error that is not for a file has no path.
        let path = PathBuf::from(location["path"].as_str().unwrap_or(""));
        // An error that is not for a line has the position 0:0.
        let position = |key: &str| location.get("start").and_then(|start| start.get(key)).and_then(Value::as_u64).map_or(1, |value| value.max(1) as u32);
        diagnostics.push(Diagnostic::tool(
            Linter::Biome,
            path,
            position("line"),
            position("column"),
            item["category"].as_str().unwrap_or("unknown").to_owned(),
            item["message"].as_str().unwrap_or("").to_owned(),
        ));
    }
    Ok(diagnostics)
}
