// A `crate::ops` path is outside the `ops` module.
// Move the code into the `ops` module, or move the shared item out of it.
// Why a lint rule: Only the ops router uses the code in the `ops` module.

use std::path::{Path, PathBuf};

use syn::visit::Visit;
use syn::{Ident, Macro, Path as SynPath, UseTree, visit};

use crate::diagnostic::Diagnostic;
use crate::file::place::Place;
use crate::file::rs::macro_body::stmts;
use crate::file::rs::{RsFile, position};
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "ops-import",
    reason: "Only the ops router uses the code in the `ops` module.",
};

pub fn diagnose(path: &Path, file: &RsFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let place = Place::new(path, srcs);
    if place.in_folder("ops")
        || place.is_file("ops.rs")
        || place.is_file("main.rs")
        || place.in_folder("tests")
    {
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
        let mut segments = path.segments.iter();
        if let (Some(first), Some(second)) = (segments.next(), segments.next()) {
            report_pair(
                &first.ident,
                &second.ident,
                self.path,
                &mut self.diagnostics,
            );
        }
        visit::visit_path(self, path);
    }

    fn visit_use_tree(&mut self, tree: &UseTree) {
        if let UseTree::Path(use_path) = tree
            && use_path.ident == "crate"
        {
            report_use(
                &use_path.ident,
                &use_path.tree,
                self.path,
                &mut self.diagnostics,
            );
        }
    }

    fn visit_macro(&mut self, mac: &Macro) {
        visit::visit_macro(self, mac);
        for stmt in &stmts(mac) {
            self.visit_stmt(stmt);
        }
    }
}

fn report_use(first: &Ident, tree: &UseTree, path: &Path, diagnostics: &mut Vec<Diagnostic>) {
    match tree {
        UseTree::Path(use_path) => report_pair(first, &use_path.ident, path, diagnostics),
        UseTree::Name(name) => report_pair(first, &name.ident, path, diagnostics),
        UseTree::Rename(name) => report_pair(first, &name.ident, path, diagnostics),
        UseTree::Group(group) => {
            for item in &group.items {
                report_use(first, item, path, diagnostics);
            }
        }
        UseTree::Glob(_) => {}
    }
}

fn report_pair(first: &Ident, second: &Ident, path: &Path, diagnostics: &mut Vec<Diagnostic>) {
    if first != "crate" || second != "ops" {
        return;
    }
    let (line, column) = position(second.span());
    diagnostics.push(Diagnostic::new(
        path,
        line,
        column,
        RULE,
        "A `crate::ops` path is outside the `ops` module.",
        "Move the code into the `ops` module, or move the shared item out of it.",
    ));
}
