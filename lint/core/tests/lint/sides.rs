use std::env;
use std::fs;
use std::path::Path;
use std::process;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::lint::config::LintConfig;
use ian_lint_core::lint::lint;
use ian_lint_core::lint::rule::Rule;
use ian_lint_core::lint::rule::Rules;

const RULES: Rules = Rules {
    project_structure: &[],
    fe_structure: &[],
    rs_structure: &[],
    image: &[],
    css: &[],
    rs: &[|path, _| vec![Diagnostic::ian_lint(path, 1, 1, Rule { id: "rs", reason: None }, "problem", "fix")]],
    ts: &[],
};

/// The result of `lint` for a root with these files.
#[expect(clippy::unwrap_in_result, reason = "The helper panics when it cannot use its folder.")]
fn lint_files(name: &str, be: &str, files: &[(&str, &str)]) -> Result<Vec<(String, &'static str)>, String> {
    let root = env::temp_dir().join(format!("ian-lint-lint-{name}-{}", process::id()));
    for (path, text) in files {
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    let result = lint(
        &root,
        &RULES,
        &LintConfig {
            fe: Some(Path::new("frontend")),
            be: Some(Path::new(be)),
        },
    );
    fs::remove_dir_all(root).unwrap();
    result.map(|found| found.into_iter().map(|item| (item.path.display().to_string(), item.rule.id)).collect())
}

#[test]
fn a_path_is_relative_to_the_root_and_a_side_with_no_folder_is_not_checked() {
    let files = [("backend/src/a.rs", "")];
    let paths = |name, be| -> Vec<String> { lint_files(name, be, &files).unwrap().into_iter().map(|(path, _)| path).collect() };
    assert_eq!(paths("folder", "backend"), ["backend/src/a.rs"]);
    assert_eq!(paths("root", "."), ["./backend/src/a.rs"]);
}

#[test]
fn a_root_with_no_side_is_an_error() {
    let error = lint_files("no-side", "backend", &[("src/a.rs", "")]).unwrap_err();
    assert!(error.ends_with("The root has no frontend folder and no backend folder."), "{error}");
}

#[test]
fn a_file_that_does_not_parse_is_an_error_with_the_folder_of_its_side() {
    let error = lint_files("parse-error", "backend", &[("backend/src/a.rs", "fn (")]).unwrap_err();
    assert!(error.starts_with("backend: src/a.rs: "), "{error}");
}

#[test]
fn root_that_does_not_exist_is_an_error() {
    let config = LintConfig { fe: None, be: Some(Path::new(".")) };
    assert!(lint(Path::new("does-not-exist"), &RULES, &config).unwrap_err().starts_with("does-not-exist: "));
}
