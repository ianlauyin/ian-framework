#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::tests_outside_test_module,
    reason = "An integration test file is a test module."
)]

use std::env;
use std::fs;
use std::process;
use std::process::Command;

/// The exit code, the output, and the error output of the program for a root with these files.
fn run(name: &str, files: &[(&str, &str)]) -> (Option<i32>, String, String) {
    let root = env::temp_dir().join(format!("ian-lint-e2e-{name}-{}", process::id()));
    for (path, text) in files {
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    let output = Command::new(env!("CARGO_BIN_EXE_ian-lint")).arg(&root).output().unwrap();
    fs::remove_dir_all(root).unwrap();
    let text = |bytes: Vec<u8>| String::from_utf8(bytes).unwrap();
    (output.status.code(), text(output.stdout), text(output.stderr))
}

#[test]
fn a_root_with_no_error_gives_the_code_0() {
    assert_eq!(run("clean", &[("backend/src/app.rs", "fn run() {}\n")]), (Some(0), String::new(), String::new()));
}

#[test]
fn a_lint_error_gives_the_code_1_and_the_report() {
    let (code, stdout, stderr) = run("error", &[("backend/src/app.rs", "fn run() {\n    panic!();\n}\n")]);
    assert_eq!(code, Some(1));
    assert!(
        stdout.starts_with("backend/src/app.rs:2:5 ian-lint/no-panic: `panic!` can stop the process.\n    fix: Return an error.\n"),
        "{stdout}"
    );
    assert!(stdout.contains("\nwhy each rule exists:\nian-lint/no-panic: "), "{stdout}");
    assert_eq!(stderr, "lint failed. Correct each error, then run the command again.\n");
}

#[test]
fn a_file_that_does_not_parse_gives_the_code_2() {
    let (code, stdout, stderr) = run("parse-error", &[("backend/src/app.rs", "fn (")]);
    assert_eq!((code, stdout.as_str()), (Some(2), ""));
    assert!(stderr.contains("src/app.rs: 1:4: The file does not parse"), "{stderr}");
}

#[test]
fn a_root_with_no_side_gives_the_code_2() {
    let (code, stdout, stderr) = run("no-side", &[("src/app.rs", "")]);
    assert_eq!((code, stdout.as_str()), (Some(2), ""));
    assert!(stderr.contains("The root has no frontend folder and no backend folder."), "{stderr}");
}
