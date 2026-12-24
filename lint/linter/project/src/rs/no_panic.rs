use std::path::Path;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::rs::RsFile;
use ian_lint_core::file::rs::panic_site::PanicCause;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "no-panic",
    reason: Some("A panic in request-time code stops the server. Only `src/lib.rs`, which starts the app, can stop the process."),
};

pub fn diagnose(path: &Path, file: &RsFile) -> Vec<Diagnostic> {
    if !path.starts_with("src") || path == Path::new("src/lib.rs") {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    for site in file.panic_sites() {
        let (problem, fix) = match site.cause {
            PanicCause::Call(name) => (format!("`{name}` can stop the process."), "Return an error."),
            PanicCause::Index => ("An index can stop the process.".to_owned(), "Use `get`, or a pattern."),
        };
        diagnostics.push(Diagnostic::ian_lint(path, site.at.line as u32, site.at.column as u32 + 1, RULE, problem, fix));
    }
    diagnostics
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::rs::tests::with_source;

    const SOURCE: &str = "fn run(list: &[u8]) -> u8 {\n    list.first().unwrap();\n    list[0]\n}\n";

    #[test]
    fn a_panic_in_each_other_source_file_fails() {
        for path in ["src/main.rs", "src/app.rs", "src/router/lib.rs"] {
            let found = with_source(Path::new(path), SOURCE, diagnose);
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
    fn a_panic_in_lib_rs_passes() {
        assert!(with_source(Path::new("src/lib.rs"), SOURCE, diagnose).is_empty());
    }

    #[test]
    fn a_file_that_is_not_in_src_passes() {
        assert!(with_source(Path::new("tests/app.rs"), SOURCE, diagnose).is_empty());
    }
}
