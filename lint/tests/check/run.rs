use std::fs;
use std::path::Path;

use ian_lint::{Report, Side, lint};

use crate::project::{CONFIG, project};

fn report(name: &str, files: &[(&str, &[u8])], side: Side) -> Report {
    let mut all = vec![("lint.config.json", CONFIG.as_bytes())];
    all.extend_from_slice(files);
    let root = project(name, &all);
    let report = lint(&root, side);
    fs::remove_dir_all(root).expect("test folder is removed");
    report
}

fn rules(report: &Report) -> Vec<&str> {
    report.diagnostics.iter().map(|item| item.rule.id).collect()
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
    let files: &[(&str, &[u8])] = &[
        ("api/src/lib.rs", b"pub fn run() {}\n"),
        ("web/src/a.ts", b"export const a = 1;\n"),
        ("web/src/a.css", b"a {}\n"),
    ];
    let report = report("run-ok", files, Side::All);
    assert!(report.diagnostics.is_empty());
    assert!(report.failures.is_empty());
}

#[test]
fn each_side_checks_only_its_src_and_tests_folders() {
    let all = report("run-all", FILES, Side::All);
    assert_eq!(rules(&all), vec!["private-static", "no-top-level-arrow"]);
    assert!(
        all.diagnostics[0]
            .path
            .ends_with(Path::new("api/src/lib.rs"))
    );
    assert!(all.diagnostics[1].path.ends_with(Path::new("web/src/a.ts")));
    assert!(all.failures.is_empty());
    let fe = report("run-fe", FILES, Side::Fe);
    assert_eq!(rules(&fe), vec!["no-top-level-arrow"]);
    let be = report("run-be", FILES, Side::Be);
    assert_eq!(rules(&be), vec!["private-static"]);
}

#[test]
fn a_rule_for_the_two_sides_runs_on_each_side() {
    let files: &[(&str, &[u8])] = &[
        ("api/src/lib.rs", b"pub fn run() {}\n"),
        ("api/src/router/api/account/logout.rs", b""),
        (
            "web/src/util/ajax/api/account/login.ts",
            b"export function accountLoginAjax() {}\n",
        ),
    ];
    for (name, side) in [
        ("run-two-all", Side::All),
        ("run-two-fe", Side::Fe),
        ("run-two-be", Side::Be),
    ] {
        assert_eq!(rules(&report(name, files, side)), vec!["ajax-tree"]);
    }
}

#[test]
fn a_node_modules_folder_is_not_checked() {
    let files: &[(&str, &[u8])] = &[
        ("web/src/a.ts", b"export const a = 1;\n"),
        ("web/src/node_modules/pkg/index.ts", b"const a = () => 1;\n"),
        (
            "web/tests/node_modules/pkg/index.ts",
            b"const a = () => 1;\n",
        ),
        ("api/src/lib.rs", b"pub fn run() {}\n"),
        (
            "api/src/node_modules/lib.rs",
            b"pub static NAME: u32 = 1;\n",
        ),
    ];
    let report = report("run-node-modules", files, Side::All);
    assert!(report.diagnostics.is_empty(), "{:?}", rules(&report));
    assert!(report.failures.is_empty());
}

#[test]
fn a_rust_test_file_is_checked() {
    let files: &[(&str, &[u8])] = &[
        ("api/src/lib.rs", b"pub fn run() {}\n"),
        ("api/tests/run.rs", b"use crate::a::b;\nuse other::c;\n"),
    ];
    let report = report("run-rs-test", files, Side::Be);
    assert_eq!(rules(&report), vec!["import-order"]);
    assert!(
        report.diagnostics[0]
            .path
            .ends_with(Path::new("api/tests/run.rs"))
    );
}

#[test]
fn a_test_file_in_the_tests_folder_skips_the_source_rules() {
    let source = b"import { it } from \"vitest\";\n\nexport const name = \"a\";\nconst value = 1;\n\nit(\"runs\", () => {});\n";
    let passes: &[(&str, &[u8])] = &[
        ("web/src/a.ts", b"export const a = 1;\n"),
        ("web/tests/a.test.ts", source),
    ];
    assert!(
        report("run-ts-test-ok", passes, Side::Fe)
            .diagnostics
            .is_empty()
    );
    let fails: &[(&str, &[u8])] = &[
        ("web/src/a.ts", b"export const a = 1;\n"),
        ("web/tests/a.test.ts", b"const a = () => 1;\n"),
        ("web/src/a.test.ts", source),
    ];
    let found = report("run-ts-test", fails, Side::Fe);
    assert_eq!(
        rules(&found),
        vec!["test-path", "declaration-order", "no-top-level-arrow"]
    );
    assert!(
        found.diagnostics[0]
            .path
            .ends_with(Path::new("web/src/a.test.ts"))
    );
    assert!(
        found.diagnostics[2]
            .path
            .ends_with(Path::new("web/tests/a.test.ts"))
    );
}

#[test]
fn a_file_that_does_not_parse_is_a_failure() {
    let files: &[(&str, &[u8])] = &[
        ("api/src/lib.rs", b"// a comment\nfn ("),
        ("web/src/a.ts", b"// a comment\nexport const = ;\n"),
    ];
    let report = report("run-parse", files, Side::All);
    assert!(report.diagnostics.is_empty());
    assert_eq!(report.failures.len(), 1);
    let errors: Vec<_> = report.failures[0].output.lines().collect();
    assert_eq!(errors.len(), 2);
    assert!(errors[0].contains("lib.rs:2:4: The file does not parse"));
    assert!(errors[1].contains("a.ts:2:14: The file does not parse"));
}

#[test]
fn a_file_that_the_linter_cannot_read_is_a_failure() {
    let files: &[(&str, &[u8])] = &[("api/src/lib.rs", &[0xff, 0xfe])];
    let report = report("run-read", files, Side::All);
    assert!(report.diagnostics.is_empty());
    assert_eq!(report.failures.len(), 1);
    assert!(report.failures[0].output.contains("lib.rs"));
}

#[test]
fn a_root_with_no_config_is_a_failure() {
    let root = project("run-config", &[]);
    let report = lint(&root, Side::All);
    fs::remove_dir_all(root).expect("test folder is removed");
    assert!(report.diagnostics.is_empty());
    assert_eq!(report.failures.len(), 1);
}

#[test]
fn an_ignore_comment_stops_its_rule_on_one_line() {
    let files: &[(&str, &[u8])] = &[
        (
            "api/src/lib.rs",
            b"// ian-lint-ignore private-static: the reason\npub static A: u32 = 1;\npub static B: u32 = 1; // ian-lint-ignore private-static: the reason\npub static C: u32 = 1;\n",
        ),
        (
            "web/src/a.ts",
            b"// ian-lint-ignore no-top-level-arrow: the reason\nconst a = () => 1;\nconst b = () => 1;\n",
        ),
    ];
    let report = report("run-ignore", files, Side::All);
    let found: Vec<_> = report
        .diagnostics
        .iter()
        .map(|item| (item.line, item.rule.id))
        .collect();
    assert_eq!(
        found,
        vec![(4, "private-static"), (3, "no-top-level-arrow")]
    );
}
