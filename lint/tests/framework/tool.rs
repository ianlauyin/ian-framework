use std::path::{Path, PathBuf};
use std::{env, fs, process};

use ian_lint::diagnostic::{Diagnostic, Linter};
use ian_lint::tool::{biome, stylelint};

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
    let diagnostics = biome::parse(json).unwrap();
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
    assert!(biome::parse(r#"{"summary": {"errors": 0}, "diagnostics": [], "command": "check"}"#).unwrap().is_empty());
}

#[test]
fn text_that_is_not_the_json_of_the_tool_is_a_parse_error() {
    let stylelint_failures = ["Error: ENOENT: no such file or directory", "", "{}"].map(|text| stylelint::parse(text, Path::new(".")).unwrap_err());
    let biome_failures = ["configuration: Biome exited because the configuration resulted in errors.", "[]"].map(|text| biome::parse(text).unwrap_err());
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
    let diagnostics = stylelint::parse(&json, &root).unwrap();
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
    assert!(stylelint::parse("[]", Path::new(".")).unwrap().is_empty());
}

fn package(name: &str, files: &[&str]) -> PathBuf {
    let root = env::temp_dir().join(format!("ian-lint-stylelint-{name}-{}", process::id()));
    for path in files {
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "").unwrap();
    }
    root
}

#[test]
fn stylelint_does_not_run_with_no_css_below_src() {
    let root = package("no-css", &["web/stylelint.config.js", "web/src/index.tsx"]);
    let packages = [PathBuf::from("web")];
    assert!(stylelint::run(&root, &packages, &[]).unwrap().is_empty());
    assert!(stylelint::run(&root, &packages, &[Path::new("web/coverage/base.css"), Path::new("api/src/a.css")]).unwrap().is_empty());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn package_with_no_stylelint_configuration_is_a_failure() {
    let root = package("no-config", &["web/src/index.tsx"]);
    let failure = stylelint::run(&root, &[PathBuf::from("web")], &[]).unwrap_err();
    fs::remove_dir_all(root).unwrap();
    assert_eq!(failure.linter, Linter::Stylelint);
    assert!(failure.output.ends_with("has no Stylelint configuration. Add a `stylelint.config.js` to the frontend project."));
}

#[test]
fn tools_do_not_run_with_no_frontend_package() {
    let root = Path::new("/no/such/folder");
    assert!(biome::run(root, &[]).unwrap().is_empty());
    assert!(stylelint::run(root, &[], &[]).unwrap().is_empty());
}
