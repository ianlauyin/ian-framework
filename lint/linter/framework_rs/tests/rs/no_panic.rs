use std::path::Path;

use ian_lint_core::file::rs::RsFile;
use ian_lint_framework_rs::rule::rs::no_panic::diagnose;

const SOURCE: &str = "fn run(list: &[u8]) -> u8 {\n    list.first().unwrap();\n    list[0]\n}\n";

#[test]
fn a_panic_in_each_source_file_fails() {
    for path in ["src/lib.rs", "src/app.rs"] {
        let found = diagnose(Path::new(path), &RsFile::parse(SOURCE).unwrap());
        let errors: Vec<_> = found.iter().map(|item| (item.line, item.column, item.problem.as_str(), item.fix.as_deref())).collect();
        assert_eq!(
            errors,
            [
                (2, 18, "`unwrap` can stop the process.", Some("Return an error.")),
                (3, 10, "An index can stop the process.", Some("Use `get`, or a pattern.")),
            ],
            "{path}"
        );
    }
}

#[test]
fn a_file_that_is_not_in_src_passes() {
    assert!(diagnose(Path::new("tests/app.rs"), &RsFile::parse(SOURCE).unwrap()).is_empty());
}
