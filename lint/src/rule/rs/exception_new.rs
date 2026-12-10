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
    reason: "The `exception!` macro builds an `Exception`.",
};

pub fn diagnose(path: &Path, file: &RsFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    diagnose_file(path, file, srcs, false)
}

pub fn diagnose_framework(path: &Path, file: &RsFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    diagnose_file(path, file, srcs, true)
}

fn diagnose_file(
    path: &Path,
    file: &RsFile,
    srcs: &[PathBuf],
    allow_exception_rs: bool,
) -> Vec<Diagnostic> {
    if allow_exception_rs && Place::new(path, srcs).is_file("exception.rs") {
        return Vec::new();
    }
    let mut pass = Pass {
        path,
        diagnostics: Vec::new(),
    };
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
                self.diagnostics.push(Diagnostic::new(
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
