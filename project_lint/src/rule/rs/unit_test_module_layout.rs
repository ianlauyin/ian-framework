// The test module has the name `{name}`.
// Name the test module `test`.
// The test module is not the last item of the file.
// Move the test module to the end of the file.
// Why a lint rule: Each source file has its unit tests at the same place and with the same name.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::place::PackageRelativePath;
use crate::file::rs::ParsedRustFile;
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "unit-test-module-layout",
    reason: Some("Each source file has its unit tests at the same place and with the same name."),
};

const NAME: &str = "test";

pub fn diagnose(path: &Path, file: &ParsedRustFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    if PackageRelativePath::new(path, srcs).in_folder("tests") {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    for module in &file.test_modules {
        if module.name != NAME {
            diagnostics.push(Diagnostic::ian_project_lint(
                path,
                module.line,
                module.column,
                RULE,
                format!("The test module has the name `{}`.", module.name),
                format!("Name the test module `{NAME}`."),
            ));
        }
        if !module.is_last {
            diagnostics.push(Diagnostic::ian_project_lint(
                path,
                module.line,
                module.column,
                RULE,
                "The test module is not the last item of the file.",
                "Move the test module to the end of the file.",
            ));
        }
    }
    diagnostics
}

#[cfg(test)]
mod tests {
    use super::*;

    fn problems(path: &str, source: &str) -> Vec<(u32, String)> {
        let mut file = ParsedRustFile::parse(source).expect("the source is parsed");
        file.remove_test_items();
        let found = diagnose(Path::new(path), &file, &[PathBuf::from("api/src")]);
        found.into_iter().map(|item| (item.line, item.problem)).collect()
    }

    #[test]
    fn a_test_module_with_the_name_at_the_end_passes() {
        let source = "fn run() {}\n\n#[cfg(test)]\nmod test {\n    #[test]\n    fn runs() {}\n}\n";
        assert!(problems("api/src/app.rs", source).is_empty());
        assert!(problems("api/src/app.rs", "fn run() {}\n").is_empty());
    }

    #[test]
    fn a_test_module_with_a_different_name_or_place_fails() {
        let source = "#[cfg(test)]\nmod tests {}\n\nfn run() {}\n";
        assert_eq!(
            problems("api/src/app.rs", source),
            [
                (2, "The test module has the name `tests`.".to_owned()),
                (2, "The test module is not the last item of the file.".to_owned()),
            ]
        );
    }

    #[test]
    fn a_line_that_declares_the_test_folder_is_not_checked() {
        assert!(problems("api/src/main.rs", "#[cfg(test)]\nmod tests;\n\nfn main() {}\n").is_empty());
    }

    #[test]
    fn a_test_file_is_not_checked() {
        let source = "#[cfg(test)]\nmod tests {}\n\nfn run() {}\n";
        assert!(problems("api/tests/app.rs", source).is_empty());
    }
}
