// `Exception::__new` builds an `Exception` outside `exception.rs`.
// Build the `Exception` with `exception!`.
// Why a lint rule: The `exception!` macro builds an `Exception`.

use std::path::{Path, PathBuf};

use syn::spanned::Spanned as _;
use syn::visit::Visit;
use syn::{Macro, Path as SynPath, visit};

use crate::diagnostic::Diagnostic;
use crate::file::place::Place;
use crate::file::rs::macro_body::stmts;
use crate::file::rs::{RsFile, position};
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "exception-new",
    reason: Some("The `exception!` macro builds an `Exception`."),
};

pub fn diagnose(path: &Path, file: &RsFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    diagnose_file(path, file, srcs, false)
}

pub fn diagnose_framework(path: &Path, file: &RsFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    diagnose_file(path, file, srcs, true)
}

fn diagnose_file(path: &Path, file: &RsFile, srcs: &[PathBuf], allow_exception_rs: bool) -> Vec<Diagnostic> {
    if allow_exception_rs && Place::new(path, srcs).is_file("exception.rs") {
        return Vec::new();
    }
    let mut pass = Pass { path, diagnostics: Vec::new() };
    pass.visit_file(&file.ast);
    pass.diagnostics
}

struct Pass<'a> {
    path: &'a Path,
    diagnostics: Vec<Diagnostic>,
}

impl Visit<'_> for Pass<'_> {
    fn visit_path(&mut self, path: &SynPath) {
        let mut previous = String::new();
        for segment in &path.segments {
            let name = segment.ident.to_string();
            if previous == "Exception" && name == "__new" {
                let (line, column) = position(path.span());
                self.diagnostics.push(Diagnostic::ian_lint(
                    self.path,
                    line,
                    column,
                    RULE,
                    "`Exception::__new` builds an `Exception` outside `exception.rs`.",
                    "Build the `Exception` with `exception!`.",
                ));
                break;
            }
            previous = name;
        }
        visit::visit_path(self, path);
    }

    fn visit_macro(&mut self, mac: &Macro) {
        visit::visit_macro(self, mac);
        for stmt in &stmts(mac) {
            self.visit_stmt(stmt);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rule::rs::tests::with_source;
    use std::path::{Path, PathBuf};

    fn srcs() -> Vec<PathBuf> {
        vec![PathBuf::from("api/src")]
    }

    #[test]
    fn exception_new_in_exception_rs_passes() {
        let source = "\
fn build() {
    let _ = Exception::__new(1, 2, 3, 4, 5);
}
";
        assert!(with_source(Path::new("api/src/exception.rs"), source, &srcs(), diagnose_framework,).is_empty());
        let other = "\
fn build() {
    Exception::new();
    let _ = \"Exception::__new\";
}
";
        assert!(with_source(Path::new("api/src/app.rs"), other, &srcs(), diagnose).is_empty());
        assert!(with_source(Path::new("api/src/app.rs"), other, &srcs(), diagnose_framework).is_empty());
    }

    #[test]
    fn exception_new_in_exception_rs_fails_on_the_project_ruleset() {
        let source = "\
fn build() {
    Exception::__new(1, 2, 3, 4, 5);
}
";
        let found = with_source(Path::new("api/src/exception.rs"), source, &srcs(), diagnose);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].line, 2);
        assert_eq!(found[0].rule.id, "exception-new");
        assert_eq!(found[0].problem, "`Exception::__new` builds an `Exception` outside `exception.rs`.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Build the `Exception` with `exception!`.");
    }

    #[test]
    fn exception_new_outside_exception_rs_fails() {
        let source = "\
fn build() {
    Exception::__new(1, 2, 3, 4, 5);
    crate::exception::Exception::__new(1, 2, 3, 4, 5);
}
";
        for diagnose_file in [diagnose, diagnose_framework] {
            let found = with_source(Path::new("api/src/app.rs"), source, &srcs(), diagnose_file);
            assert_eq!(found.len(), 2);
            assert_eq!(found[0].line, 2);
            assert_eq!(found[0].rule.id, "exception-new");
            assert_eq!(found[0].problem, "`Exception::__new` builds an `Exception` outside `exception.rs`.");
            assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Build the `Exception` with `exception!`.");
            assert_eq!(found[1].line, 3);
            assert!(found.iter().all(|item| item.problem == found[0].problem));
            assert!(found.iter().all(|item| item.fix.as_deref().unwrap_or_default() == found[0].fix.as_deref().unwrap_or_default()));
        }
    }

    #[test]
    fn exception_new_in_a_macro_call_fails() {
        let source = "\
fn build() {
    let _ = vec![Exception::__new(1, 2, 3, 4, 5)];
}
";
        let found = with_source(Path::new("api/src/work.rs"), source, &srcs(), diagnose);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].line, 2);
    }
}
