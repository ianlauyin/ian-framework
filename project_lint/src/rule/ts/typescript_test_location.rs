// A test file is in the source folder.
// Move the test to the `tests` folder.
// Why a lint rule: A test stays out of the source folder.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::place::{file_name, in_tests};
use crate::file::ts::ParsedTypeScriptFile;
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "typescript-test-location",
    reason: Some("A test stays out of the source folder."),
};

pub fn diagnose(path: &Path, _file: &ParsedTypeScriptFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    if in_tests(path, srcs) {
        return Vec::new();
    }
    let name = file_name(path);
    if !name.ends_with(".test.ts") && !name.ends_with(".test.tsx") {
        return Vec::new();
    }
    vec![Diagnostic::ian_project_lint(
        path,
        1,
        1,
        RULE,
        "A test file is in the source folder.",
        "Move the test to the `tests` folder.",
    )]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rule::ts::tests::with_source;
    use std::path::Path;

    #[test]
    fn a_source_file_passes() {
        let source = "export const a = 1;\n";
        assert!(with_source(Path::new("app/src/a.ts"), source, diagnose).is_empty());
        assert!(with_source(Path::new("app/src/test.tsx"), source, diagnose).is_empty());
    }

    #[test]
    fn a_test_file_in_the_source_folder_fails() {
        let source = "export const a = 1;\n";
        let found = with_source(Path::new("app/src/http/a.test.ts"), source, diagnose);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].path, Path::new("app/src/http/a.test.ts"));
        assert_eq!(found[0].line, 1);
        assert_eq!(found[0].rule.id, "typescript-test-location");
        assert_eq!(found[0].problem, "A test file is in the source folder.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Move the test to the `tests` folder.");
        assert_eq!(with_source(Path::new("app/src/http/b.test.tsx"), source, diagnose).len(), 1);
    }
}
