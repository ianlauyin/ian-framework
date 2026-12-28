//! Biome lints the TS files and the CSS files. Its configuration is the `biome.json` of the frontend project.

use std::path::Path;
use std::path::PathBuf;
use std::process::Command;

use serde_json::Value;

use super::LinterResult;
use super::program;

use crate::diagnostic::Diagnostic;
use crate::diagnostic::Linter;

const ARGS: [&str; 6] = ["check", "--formatter-enabled=false", "--reporter=json", "--max-diagnostics=none", "--error-on-warnings", "."];

pub fn run(root: &Path) -> LinterResult {
    let output = Command::new(program(root, "biome"))
        .args(ARGS)
        .current_dir(root)
        .output()
        .map_err(|error| format!("`biome` did not start: {error}. Run `pnpm install`."))?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    parse(&stdout).map_err(|error| format!("biome did not run correctly. This is not a lint error. {error}\nIts output:\n{}", format!("{stderr}{stdout}").trim()))
}

/// Reads the output of `--reporter=json`. Each item is an error: the severities `warning` and `info` are not different.
fn parse(text: &str) -> Result<Vec<Diagnostic>, String> {
    let json: Value = serde_json::from_str(text.trim()).map_err(|error| format!("output parse error: {error}"))?;
    let items = json.get("diagnostics").and_then(Value::as_array).ok_or("output parse error: the JSON has no `diagnostics` array")?;
    let mut diagnostics = Vec::new();
    for item in items {
        let location = &item["location"];
        // Biome gives a path relative to the root. An error that is not for a file has no path.
        let path = PathBuf::from(location["path"].as_str().unwrap_or(""));
        diagnostics.push(Diagnostic::tool(
            Linter::Biome,
            path,
            // An error that is not for a line has the position 0:0.
            location.pointer("/start/line").and_then(Value::as_u64).map_or(1, |line| line.max(1) as u32),
            location.pointer("/start/column").and_then(Value::as_u64).map_or(1, |column| column.max(1) as u32),
            item["category"].as_str().unwrap_or("unknown").to_owned(),
            item["message"].as_str().unwrap_or("").to_owned(),
        ));
    }
    Ok(diagnostics)
}

#[cfg(test)]
mod tests {
    use super::parse;

    use crate::diagnostic::Linter;

    #[test]
    fn json_becomes_diagnostics() {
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
        let diagnostics = parse(json).unwrap();
        assert!(diagnostics.iter().all(|diagnostic| diagnostic.linter == Linter::Biome && diagnostic.fix.is_none()));
        let lines: Vec<_> = diagnostics.iter().map(|diagnostic| diagnostic.render(false)).collect();
        assert_eq!(
            lines,
            [
                "src/util/a.ts:6:12 biome/lint/style/noNonNullAssertion: Forbidden non-null assertion.",
                "src/b.ts:1:1 biome/lint/suspicious/noDebugger: This is an unexpected use of the debugger statement.",
                "/repo/src/c.ts:1:1 biome/internalError/io: No such file or directory (os error 2)",
            ]
        );
    }

    #[test]
    fn output_with_no_errors_is_an_empty_list() {
        assert!(parse(r#"{"summary": {"errors": 0}, "diagnostics": [], "command": "check"}"#).unwrap().is_empty());
    }

    #[test]
    fn text_that_is_not_the_json_of_biome_is_a_parse_error() {
        let not_json = parse("configuration: Biome exited because the configuration resulted in errors.").unwrap_err();
        assert!(not_json.starts_with("output parse error: "));
        assert_eq!(parse("[]").unwrap_err(), "output parse error: the JSON has no `diagnostics` array");
    }
}
