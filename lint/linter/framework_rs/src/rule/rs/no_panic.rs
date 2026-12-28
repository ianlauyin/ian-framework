use std::path::Path;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::rs::RsFile;
use ian_lint_core::file::rs::panic_site::PanicCause;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "no-panic",
    reason: Some("A panic in request-time code stops the server."),
};

pub fn diagnose(path: &Path, file: &RsFile) -> Vec<Diagnostic> {
    if !path.starts_with("src") {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    for site in file.panic_sites() {
        let (problem, fix) = match site.cause {
            PanicCause::Call(name) => (format!("`{name}` can stop the process."), "Return an error."),
            PanicCause::Index => ("An index can stop the process.".to_owned(), "Use `get`, or a pattern."),
        };
        diagnostics.push(Diagnostic::ian_lint(path, site.line, site.column, RULE, problem, fix));
    }
    diagnostics
}
