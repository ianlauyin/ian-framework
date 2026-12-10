// `{name}` can stop the process.
// Return an error.
// Why a lint rule: A panic in request-time code stops the server.

use std::path::{Path, PathBuf};

use syn::visit::Visit;
use syn::{ExprMethodCall, ImplItemConst, ItemConst, Macro, visit};

use crate::diagnostic::Diagnostic;
use crate::file::place::Place;
use crate::file::rs::macro_body::stmts;
use crate::file::rs::{RsFile, position};
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "no-panic",
    reason: "A panic in request-time code stops the server.",
};

const METHODS: &[&str] = &["unwrap", "expect"];
const MACROS: &[&str] = &["panic", "unreachable", "todo"];

pub fn diagnose(path: &Path, file: &RsFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    diagnose_file(path, file, srcs, true)
}

pub fn diagnose_framework(path: &Path, file: &RsFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    diagnose_file(path, file, srcs, false)
}

fn diagnose_file(
    path: &Path,
    file: &RsFile,
    srcs: &[PathBuf],
    allow_main: bool,
) -> Vec<Diagnostic> {
    let place = Place::new(path, srcs);
    if place.in_folder("tests") || (allow_main && place.is_file("main.rs")) {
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
    fn visit_item_const(&mut self, _item: &ItemConst) {}

    fn visit_impl_item_const(&mut self, _item: &ImplItemConst) {}

    fn visit_expr_method_call(&mut self, call: &ExprMethodCall) {
        if METHODS.iter().any(|name| call.method == name) {
            let (line, column) = position(call.method.span());
            self.diagnostics.push(Diagnostic::new(
                self.path,
                line,
                column,
                RULE,
                format!("`{}` can stop the process.", call.method),
                "Return an error.",
            ));
        }
        visit::visit_expr_method_call(self, call);
    }

    fn visit_macro(&mut self, mac: &Macro) {
        if let Some(last) = mac.path.segments.last()
            && MACROS.iter().any(|name| last.ident == name)
        {
            let (line, column) = position(last.ident.span());
            self.diagnostics.push(Diagnostic::new(
                self.path,
                line,
                column,
                RULE,
                format!("`{}!` can stop the process.", last.ident),
                "Return an error.",
            ));
        }
        visit::visit_macro(self, mac);
        for stmt in &stmts(mac) {
            self.visit_stmt(stmt);
        }
    }
}
