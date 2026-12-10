// The path uses `super::super`.
// Use a `crate::` path.
// Why a lint rule: A `super::super` path breaks when the module moves.

use std::path::{Path, PathBuf};

use syn::spanned::Spanned as _;
use syn::visit::Visit;
use syn::{Macro, Path as SynPath, UseTree, visit};

use crate::diagnostic::Diagnostic;
use crate::file::rs::macro_body::stmts;
use crate::file::rs::{RsFile, position};
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "super-path",
    reason: "A `super::super` path breaks when the module moves.",
};

pub fn diagnose(path: &Path, file: &RsFile, _srcs: &[PathBuf]) -> Vec<Diagnostic> {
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
        let mut previous = false;
        for segment in &path.segments {
            let is_super = segment.ident == "super";
            if previous && is_super {
                report_super(self.path, &mut self.diagnostics, path.span());
                break;
            }
            previous = is_super;
        }
        visit::visit_path(self, path);
    }

    fn visit_use_tree(&mut self, tree: &UseTree) {
        report_use(tree, false, self.path, &mut self.diagnostics);
    }

    fn visit_macro(&mut self, mac: &Macro) {
        visit::visit_macro(self, mac);
        for stmt in &stmts(mac) {
            self.visit_stmt(stmt);
        }
    }
}

fn report_use(tree: &UseTree, previous: bool, path: &Path, diagnostics: &mut Vec<Diagnostic>) {
    match tree {
        UseTree::Path(use_path) => {
            let is_super = use_path.ident == "super";
            if previous && is_super {
                report_super(path, diagnostics, use_path.ident.span());
            }
            report_use(&use_path.tree, is_super, path, diagnostics);
        }
        UseTree::Group(group) => {
            for item in &group.items {
                report_use(item, previous, path, diagnostics);
            }
        }
        UseTree::Name(name) => {
            if previous && name.ident == "super" {
                report_super(path, diagnostics, name.ident.span());
            }
        }
        UseTree::Rename(name) => {
            if previous && name.ident == "super" {
                report_super(path, diagnostics, name.ident.span());
            }
        }
        UseTree::Glob(_) => {}
    }
}

fn report_super(path: &Path, diagnostics: &mut Vec<Diagnostic>, span: proc_macro2::Span) {
    let (line, column) = position(span);
    diagnostics.push(Diagnostic::new(
        path,
        line,
        column,
        RULE,
        "The path uses `super::super`.",
        "Use a `crate::` path.",
    ));
}
