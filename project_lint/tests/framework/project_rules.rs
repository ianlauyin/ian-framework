use std::fs;
use std::path::{Path, PathBuf};

use ian_project_lint::config::load_config;
use ian_project_lint::diagnostic::Diagnostic;
use ian_project_lint::file_tree::SourceFileIndex;
use ian_project_lint::runner::run_builtin_rules;
use ian_project_lint::{CheckScope, run_checks};

use crate::test_fixtures::{CONFIG, project};

/// The diagnostics of the rules of this program, in order. The error is for a file that the walk cannot read or parse.
fn check(name: &str, files: &[(&str, &[u8])], side: CheckScope) -> Result<Vec<Diagnostic>, String> {
    let mut all = vec![("project-lint.json", CONFIG.as_bytes())];
    all.extend_from_slice(files);
    let root = project(name, &all);
    let config = load_config(&root)?;
    let tree = SourceFileIndex::scan_and_parse(&root, &src_folders(&config.frontend), &src_folders(&config.backend));
    fs::remove_dir_all(root).map_err(|error| error.to_string())?;
    let mut diagnostics = run_builtin_rules(&tree?, &config, side);
    diagnostics.sort();
    Ok(diagnostics)
}

fn report(name: &str, files: &[(&str, &[u8])], side: CheckScope) -> Vec<Diagnostic> {
    check(name, files, side).expect("files are parsed")
}

fn src_folders(packages: &[PathBuf]) -> Vec<PathBuf> {
    packages.iter().map(|package| package.join("src")).collect()
}

fn rules(report: &[Diagnostic]) -> Vec<&str> {
    report.iter().map(|item| item.rule.id).collect()
}

const FILES: &[(&str, &[u8])] = &[
    ("api/src/lib.rs", b"pub static NAME: u32 = 1;\n"),
    ("api/other/lib.rs", b"pub static NAME: u32 = 1;\n"),
    ("web/src/a.ts", b"const a = () => 1;\n"),
    ("web/other/a.ts", b"const a = () => 1;\n"),
    ("api/build.rs", b"pub static NAME: u32 = 1;\n"),
    ("web/vite.config.ts", b"const a = () => 1;\n"),
];

#[test]
fn a_project_with_no_error_passes() {
    let files: &[(&str, &[u8])] = &[("api/src/lib.rs", b"pub fn run() {}\n"), ("web/src/a.ts", b"export const a = 1;\n"), ("web/src/style/a.css", b"a {}\n")];
    let report = report("run-ok", files, CheckScope::All);
    assert!(report.is_empty());
}

#[test]
fn each_side_checks_only_its_src_and_tests_folders() {
    let all = report("run-all", FILES, CheckScope::All);
    assert_eq!(rules(&all), vec!["private-static", "no-top-level-arrow"]);
    assert!(all[0].path.ends_with(Path::new("api/src/lib.rs")));
    assert!(all[1].path.ends_with(Path::new("web/src/a.ts")));
    let frontend = report("run-frontend", FILES, CheckScope::Frontend);
    assert_eq!(rules(&frontend), vec!["no-top-level-arrow"]);
    let backend = report("run-backend", FILES, CheckScope::Backend);
    assert_eq!(rules(&backend), vec!["private-static"]);
}

#[test]
fn a_rule_for_the_two_sides_runs_on_each_side() {
    let files: &[(&str, &[u8])] = &[
        ("api/src/lib.rs", b"pub fn run() {}\n"),
        ("api/src/router/api/account/logout.rs", b""),
        ("web/src/api/services/account/login.ts", b"export function accountLoginRequest() {}\n"),
    ];
    for (name, side) in [("run-two-all", CheckScope::All), ("run-two-frontend", CheckScope::Frontend), ("run-two-backend", CheckScope::Backend)] {
        assert_eq!(rules(&report(name, files, side)), vec!["api-service-router-tree-match"]);
    }
}

#[test]
fn a_node_modules_folder_is_not_checked() {
    let files: &[(&str, &[u8])] = &[
        ("web/src/a.ts", b"export const a = 1;\n"),
        ("web/src/node_modules/pkg/index.ts", b"const a = () => 1;\n"),
        ("web/tests/node_modules/pkg/index.ts", b"const a = () => 1;\n"),
        ("api/src/lib.rs", b"pub fn run() {}\n"),
        ("api/src/node_modules/lib.rs", b"pub static NAME: u32 = 1;\n"),
    ];
    let report = report("run-node-modules", files, CheckScope::All);
    assert!(report.is_empty(), "{:?}", rules(&report));
}

#[test]
fn a_rust_test_file_is_checked() {
    let files: &[(&str, &[u8])] = &[("api/src/lib.rs", b"pub fn run() {}\n"), ("api/tests/run.rs", b"use crate::a::b;\nuse other::c;\n")];
    let report = report("run-rs-test", files, CheckScope::Backend);
    assert_eq!(rules(&report), vec!["import-order"]);
    assert!(report[0].path.ends_with(Path::new("api/tests/run.rs")));
}

#[test]
fn a_test_file_in_the_tests_folder_skips_the_source_rules() {
    let source = b"import { it } from \"vitest\";\n\nexport const name = \"a\";\nconst value = 1;\n\nit(\"runs\", () => {});\n";
    let passes: &[(&str, &[u8])] = &[("web/src/a.ts", b"export const a = 1;\n"), ("web/tests/a.test.ts", source)];
    assert!(report("run-ts-test-ok", passes, CheckScope::Frontend).is_empty());
    let fails: &[(&str, &[u8])] = &[
        ("web/src/a.ts", b"export const a = 1;\n"),
        ("web/tests/a.test.ts", b"const a = () => 1;\n"),
        ("web/src/a.test.ts", source),
    ];
    let found = report("run-ts-test", fails, CheckScope::Frontend);
    assert_eq!(rules(&found), vec!["typescript-test-location", "declaration-order", "no-top-level-arrow"]);
    assert!(found[0].path.ends_with(Path::new("web/src/a.test.ts")));
    assert!(found[2].path.ends_with(Path::new("web/tests/a.test.ts")));
}

#[test]
fn a_file_that_does_not_parse_stops_the_walk() {
    let rust: &[(&str, &[u8])] = &[("api/src/lib.rs", b"// a comment\nfn (")];
    let error = check("run-parse-rs", rust, CheckScope::All).unwrap_err();
    assert!(error.starts_with("api/src/lib.rs: 2:4: The file does not parse"), "{error}");
    let ts: &[(&str, &[u8])] = &[("web/src/a.ts", b"// a comment\nexport const = ;\n")];
    assert_eq!(check("run-parse-ts", ts, CheckScope::All), Err("web/src/a.ts: The parser cannot read this file.".to_owned()));
    let css: &[(&str, &[u8])] = &[("web/src/a.css", b".a {\n")];
    assert_eq!(check("run-parse-css", css, CheckScope::All), Err("web/src/a.css: a `{` is not closed".to_owned()));
}

#[test]
fn a_file_that_the_linter_cannot_read_stops_the_walk() {
    let files: &[(&str, &[u8])] = &[("api/src/lib.rs", &[0xff, 0xfe])];
    let error = check("run-read", files, CheckScope::All).unwrap_err();
    assert!(error.starts_with("api/src/lib.rs: "), "{error}");
}

#[test]
fn a_root_with_no_config_is_an_error() {
    let root = project("run-config", &[]);
    let report = run_checks(&root, CheckScope::All);
    fs::remove_dir_all(root).expect("test folder is removed");
    assert!(report.is_err());
}

#[test]
fn an_ignore_comment_stops_its_rule_on_one_line() {
    let files: &[(&str, &[u8])] = &[
        (
            "api/src/lib.rs",
            b"// ian-project-lint-ignore private-static: the reason\npub static A: u32 = 1;\npub static B: u32 = 1; // ian-project-lint-ignore private-static: the reason\npub static C: u32 = 1;\n",
        ),
        ("web/src/a.ts", b"// ian-project-lint-ignore no-top-level-arrow: the reason\nconst a = () => 1;\nconst b = () => 1;\n"),
    ];
    let report = report("run-ignore", files, CheckScope::All);
    let found: Vec<_> = report.iter().map(|item| (item.line, item.rule.id)).collect();
    assert_eq!(found, vec![(4, "private-static"), (3, "no-top-level-arrow")]);
}
