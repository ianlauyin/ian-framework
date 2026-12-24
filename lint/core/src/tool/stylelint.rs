//! Stylelint lints the CSS files. Its configuration is the Stylelint configuration file of the frontend project.

use std::path::Path;
use std::process::Command;

use serde_json::Value;

use super::LinterResult;
use super::program;

use crate::diagnostic::Diagnostic;
use crate::diagnostic::Linter;
use crate::file::File;
use crate::file_tree::FileTree;

const ARGS: [&str; 3] = ["--formatter=json", "--allow-empty-input", "src/**/*.css"];

struct ProblemList {
    key: &'static str,
    fallback_rule: &'static str,
}

/// The lists of a file result that have problems.
const PROBLEM_LISTS: [ProblemList; 4] = [
    ProblemList {
        key: "warnings",
        fallback_rule: "unknown",
    },
    ProblemList {
        key: "parseErrors",
        fallback_rule: "parseError",
    },
    ProblemList {
        key: "invalidOptionWarnings",
        fallback_rule: "invalidOption",
    },
    ProblemList {
        key: "deprecations",
        fallback_rule: "deprecation",
    },
];

/// Stylelint starts slowly, so it runs only when the root has a `.css` file below `src/`.
pub fn has_input(files: &FileTree) -> bool {
    files.files().any(|(path, file)| matches!(file, File::Css { .. }) && path.starts_with("src"))
}

pub fn run(root: &Path) -> LinterResult {
    let output = Command::new(program(root, "stylelint"))
        .args(ARGS)
        .current_dir(root)
        .output()
        .map_err(|error| format!("`stylelint` did not start: {error}. Run `pnpm install`."))?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    parse(&stderr, root).or_else(|_| parse(&stdout, root)).map_err(|error| {
        format!(
            "stylelint did not run correctly. This is not a lint error. {error}\nIts output:\n{}",
            format!("{stderr}{stdout}").trim()
        )
    })
}

/// Reads the output of `--formatter=json`. Each item is an error: the severity `warning` is not different.
fn parse(text: &str, root: &Path) -> Result<Vec<Diagnostic>, String> {
    let json: Value = serde_json::from_str(text.trim()).map_err(|error| format!("output parse error: {error}"))?;
    let results = json.as_array().ok_or("output parse error: the JSON is not an array of file results")?;
    let mut diagnostics = Vec::new();
    for result in results {
        // Stylelint gives an absolute path.
        let source = Path::new(result["source"].as_str().unwrap_or(""));
        let path = source.strip_prefix(root).unwrap_or(source).to_path_buf();
        for ProblemList { key, fallback_rule } in PROBLEM_LISTS {
            let Some(items) = result[key].as_array() else { continue };
            for item in items {
                let rule = item["rule"].as_str().unwrap_or(fallback_rule);
                let message = item["text"].as_str().unwrap_or("");
                // The text of a rule has the rule id at its end. The diagnostic has the id already.
                let problem = message.strip_suffix(&format!(" ({rule})")).unwrap_or(message);
                diagnostics.push(Diagnostic::tool(
                    Linter::Stylelint,
                    path.clone(),
                    item["line"].as_u64().map_or(1, |line| line as u32),
                    item["column"].as_u64().map_or(1, |column| column as u32),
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
    use std::path::Path;
    use std::path::PathBuf;

    use super::has_input;
    use super::parse;

    use crate::diagnostic::Linter;
    use crate::file::File;
    use crate::file::css::CssFile;
    use crate::file_tree::FileTree;

    #[test]
    fn json_becomes_diagnostics() {
        let json = r##"[{
            "source": "/repo/ui/web/pc/src/component/Foo/index.css", "deprecations": [{"text": "The rule `x` is deprecated."}],
            "invalidOptionWarnings": [{"text": "Invalid option for rule `y`."}],
            "parseErrors": [{"line": 3, "column": 2, "stylelintType": "parseError", "text": "Cannot parse the selector."}],
            "errored": true,
            "warnings": [
                {"line": 1, "column": 18, "rule": "color-hex-length", "severity": "error", "text": "Expected \"#FFFFFF\" to be \"#FFF\" (color-hex-length)"},
                {"line": 2, "column": 1, "rule": "rule-empty-line-before", "severity": "warning", "text": "Expected empty line before rule (rule-empty-line-before)"}
            ]
        }]"##;
        let diagnostics = parse(json, Path::new("/repo/ui/web/pc")).unwrap();
        assert!(diagnostics.iter().all(|diagnostic| diagnostic.linter == Linter::Stylelint && diagnostic.fix.is_none()));
        let lines: Vec<_> = diagnostics.iter().map(|diagnostic| diagnostic.render(false)).collect();
        assert_eq!(
            lines,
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
    fn output_with_no_errors_is_an_empty_list() {
        assert!(parse("[]", Path::new(".")).unwrap().is_empty());
    }

    #[test]
    fn text_that_is_not_the_json_of_stylelint_is_a_parse_error() {
        let errors = ["Error: ENOENT: no such file or directory", "", "{}"].map(|text| parse(text, Path::new(".")).unwrap_err());
        assert!(errors.iter().all(|error| error.starts_with("output parse error: ")));
        assert_eq!(errors[2], "output parse error: the JSON is not an array of file results");
    }

    #[test]
    fn stylelint_has_input_only_with_css_below_src() {
        let tree = |paths: &[&str]| {
            let file = |path: &&str| {
                let file = if path.ends_with(".css") {
                    File::Css {
                        source: String::new(),
                        css: CssFile::parse("").unwrap(),
                    }
                } else {
                    File::Image { bytes: 0 }
                };
                (PathBuf::from(path), file.into())
            };
            FileTree {
                files: paths.iter().map(file).collect(),
            }
        };
        assert!(!has_input(&tree(&["src/logo.png", "public/logo.png"])));
        assert!(!has_input(&tree(&["coverage/base.css", "src/logo.png"])));
        assert!(has_input(&tree(&["src/module/main/Footer/index.css"])));
    }
}
