// A test file is in the source folder.
// Move the test to the `tests` folder.
// Why a lint rule: A test stays out of the source folder.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::place::{file_name, in_tests};
use crate::file::ts::TsFile;
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "test-path",
    reason: "A test stays out of the source folder.",
};

pub fn diagnose(path: &Path, _file: &TsFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    if in_tests(path, srcs) {
        return Vec::new();
    }
    let name = file_name(path);
    if !name.ends_with(".test.ts") && !name.ends_with(".test.tsx") {
        return Vec::new();
    }
    vec![Diagnostic::new(
        path,
        1,
        1,
        RULE,
        "A test file is in the source folder.",
        "Move the test to the `tests` folder.",
    )]
}
