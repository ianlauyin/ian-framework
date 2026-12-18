//! Stylelint lints the CSS files. Its configuration is the Stylelint configuration file of the frontend project.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::LinterRunFailure;
use crate::diagnostic::{Diagnostic, Linter};

const ARGS: [&str; 3] = ["--formatter=json", "--allow-empty-input", "src/**/*.css"];
const CONFIG_NAMES: [&str; 2] = ["stylelint.config.", ".stylelintrc"];

/// Runs Stylelint in each package folder of the frontend. Each path of `packages` and of `css` is relative to `root`,
/// and `css` has the CSS files of the project.
///
/// A package with no Stylelint configuration is a failure. Stylelint starts slowly, so it runs only when the package
/// has a `.css` file below `src/`.
pub fn run(root: &Path, packages: &[PathBuf], css: &[&Path]) -> Result<Vec<Diagnostic>, LinterRunFailure> {
    let mut diagnostics = Vec::new();
    for package in packages {
        let dir = root.join(package);
        let dir = fs::canonicalize(&dir).unwrap_or(dir);
        if !has_config(&dir) {
            return Err(LinterRunFailure {
                linter: Linter::Stylelint,
                output: format!("`{}` has no Stylelint configuration. Add a `stylelint.config.js` to the frontend project.", dir.display()),
            });
        }
        let src = package.join("src");
        if !css.iter().any(|path| path.starts_with(&src)) {
            continue;
        }
        let found = super::run_external_linter(Linter::Stylelint, "stylelint", &ARGS, &dir, |stdout, stderr| {
            parse_diagnostics(stderr, &dir).or_else(|_| parse_diagnostics(stdout, &dir))
        })?;
        diagnostics.extend(found.into_iter().map(|diagnostic| Diagnostic {
            path: package.join(&diagnostic.path),
            ..diagnostic
        }));
    }
    Ok(diagnostics)
}

/// Stylelint reads the configuration of the package folder or of a folder above it.
fn has_config(dir: &Path) -> bool {
    dir.ancestors().any(|folder| {
        fs::read_dir(folder).is_ok_and(|entries| {
            entries.flatten().any(|entry| {
                let name = entry.file_name();
                let name = name.to_string_lossy();
                CONFIG_NAMES.iter().any(|config| name.starts_with(config))
            })
        })
    })
}

/// Reads the output of `--formatter=json`. Each item is an error: the severity `warning` is not different.
pub fn parse_diagnostics(text: &str, root: &Path) -> Result<Vec<Diagnostic>, LinterRunFailure> {
    let json: Value = serde_json::from_str(text.trim()).map_err(|error| LinterRunFailure {
        linter: Linter::Stylelint,
        output: format!("output parse error: {error}"),
    })?;
    let results = json.as_array().ok_or_else(|| LinterRunFailure {
        linter: Linter::Stylelint,
        output: "output parse error: the JSON is not an array of file results".to_owned(),
    })?;
    let mut diagnostics = Vec::new();
    for result in results {
        // Stylelint gives an absolute path.
        let source = Path::new(result["source"].as_str().unwrap_or(""));
        let path = source.strip_prefix(root).unwrap_or(source).to_path_buf();

        // The lists of a file result that have problems, and the rule id for a list whose items have no rule id.
        for (list, default_rule) in [
            ("warnings", "unknown"),
            ("parseErrors", "parseError"),
            ("invalidOptionWarnings", "invalidOption"),
            ("deprecations", "deprecation"),
        ] {
            for item in result[list].as_array().into_iter().flatten() {
                let position = |key: &str| item[key].as_u64().map_or(1, |value| value as u32);
                let rule = item["rule"].as_str().unwrap_or(default_rule);
                let message = item["text"].as_str().unwrap_or("");
                // The text of a rule has the rule id at its end. The diagnostic has the id already.
                let problem = message.strip_suffix(&format!(" ({rule})")).unwrap_or(message);
                diagnostics.push(Diagnostic::tool(
                    Linter::Stylelint,
                    path.clone(),
                    position("line"),
                    position("column"),
                    rule.to_owned(),
                    problem.to_owned(),
                ));
            }
        }
    }
    Ok(diagnostics)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;

    use crate::diagnostic::Linter;

    fn lines(diagnostics: &[Diagnostic]) -> Vec<String> {
        diagnostics.iter().map(|diagnostic| diagnostic.render(false)).collect()
    }

    #[test]
    fn stylelint_json_becomes_diagnostics() {
        let root = env::current_dir().unwrap().canonicalize().unwrap();
        let source = root.join("src/component/Foo/index.css");
        let json = format!(
            r##"[{{
            "source": {source:?}, "deprecations": [{{"text": "The rule `x` is deprecated."}}],
            "invalidOptionWarnings": [{{"text": "Invalid option for rule `y`."}}],
            "parseErrors": [{{"line": 3, "column": 2, "stylelintType": "parseError", "text": "Cannot parse the selector."}}],
            "errored": true,
            "warnings": [
                {{"line": 1, "column": 18, "rule": "color-hex-length", "severity": "error", "text": "Expected \"#FFFFFF\" to be \"#FFF\" (color-hex-length)"}},
                {{"line": 2, "column": 1, "rule": "rule-empty-line-before", "severity": "warning", "text": "Expected empty line before rule (rule-empty-line-before)"}}
            ]
        }}]"##
        );
        let diagnostics = parse_diagnostics(&json, &root).unwrap();
        assert!(diagnostics.iter().all(|diagnostic| diagnostic.linter == Linter::Stylelint && diagnostic.fix.is_none()));
        assert_eq!(
            lines(&diagnostics),
            [
                "src/component/Foo/index.css:1:18 stylelint/color-hex-length: Expected \"#FFFFFF\" to be \"#FFF\"",
                "src/component/Foo/index.css:2:1 stylelint/rule-empty-line-before: Expected empty line before rule",
                "src/component/Foo/index.css:3:2 stylelint/parseError: Cannot parse the selector.",
                "src/component/Foo/index.css:1:1 stylelint/invalidOption: Invalid option for rule `y`.",
                "src/component/Foo/index.css:1:1 stylelint/deprecation: The rule `x` is deprecated.",
            ]
        );
    }

    #[test]
    fn stylelint_output_with_no_errors_is_an_empty_list() {
        assert!(parse_diagnostics("[]", Path::new(".")).unwrap().is_empty());
    }
}
