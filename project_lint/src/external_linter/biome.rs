//! Biome lints the TS files. Its configuration is the `biome.json` of the frontend project.

use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::LinterRunFailure;
use crate::diagnostic::{Diagnostic, Linter};

const ARGS: [&str; 6] = ["check", "--formatter-enabled=false", "--reporter=json", "--max-diagnostics=none", "--error-on-warnings", "."];

/// Runs Biome in each package folder of the frontend. Each path of `packages` is relative to `root`.
pub fn run(root: &Path, packages: &[PathBuf]) -> Result<Vec<Diagnostic>, LinterRunFailure> {
    let mut diagnostics = Vec::new();
    for package in packages {
        let found = super::run_external_linter(Linter::Biome, "biome", &ARGS, &root.join(package), |stdout, _| parse_diagnostics(stdout))?;
        diagnostics.extend(found.into_iter().map(|diagnostic| Diagnostic {
            path: package.join(&diagnostic.path),
            ..diagnostic
        }));
    }
    Ok(diagnostics)
}

/// Reads the output of `--reporter=json`. Each item is an error: the severities `warning` and `info` are not different.
pub fn parse_diagnostics(text: &str) -> Result<Vec<Diagnostic>, LinterRunFailure> {
    let json: Value = serde_json::from_str(text.trim()).map_err(|error| LinterRunFailure {
        linter: Linter::Biome,
        output: format!("output parse error: {error}"),
    })?;
    let items = json.get("diagnostics").and_then(Value::as_array).ok_or_else(|| LinterRunFailure {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostic::Linter;

    fn lines(diagnostics: &[Diagnostic]) -> Vec<String> {
        diagnostics.iter().map(|diagnostic| diagnostic.render(false)).collect()
    }

    #[test]
    fn biome_json_becomes_diagnostics() {
        let json = r#"{
        "summary": {"errors": 1, "warnings": 1, "infos": 1},
        "diagnostics": [
            {"severity": "error", "message": "Forbidden non-null assertion.", "category": "lint/style/noNonNullAssertion",
             "location": {"path": "src/util/a.ts", "start": {"line": 6, "column": 12}, "end": {"line": 6, "column": 17}}, "advices": []},
            {"severity": "info", "message": "This is an unexpected use of the debugger statement.", "category": "lint/suspicious/noDebugger",
             "location": {"path": "src/b.ts", "start": {"line": 1, "column": 1}, "end": {"line": 1, "column": 10}}, "advices": []},
            {"severity": "error", "message": "No such file or directory (os error 2)", "category": "internalError/io",
             "location": {"path": "/repo/src/c.ts", "start": {"line": 0, "column": 0}, "end": {"line": 0, "column": 0}}, "advices": []}
        ],
        "command": "check"
    }"#;
        let diagnostics = parse_diagnostics(json).unwrap();
        assert!(diagnostics.iter().all(|diagnostic| diagnostic.linter == Linter::Biome && diagnostic.fix.is_none()));
        assert_eq!(
            lines(&diagnostics),
            [
                "src/util/a.ts:6:12 biome/lint/style/noNonNullAssertion: Forbidden non-null assertion.",
                "src/b.ts:1:1 biome/lint/suspicious/noDebugger: This is an unexpected use of the debugger statement.",
                "/repo/src/c.ts:1:1 biome/internalError/io: No such file or directory (os error 2)",
            ]
        );
    }

    #[test]
    fn biome_output_with_no_errors_is_an_empty_list() {
        assert!(parse_diagnostics(r#"{"summary": {"errors": 0}, "diagnostics": [], "command": "check"}"#).unwrap().is_empty());
    }
}
