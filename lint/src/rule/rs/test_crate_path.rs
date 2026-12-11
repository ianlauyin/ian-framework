// A test file uses a `super` path.
// Use a `crate::` path.
// Why a lint rule: A `crate::` path in a test stays valid when the test file moves.

use std::path::{Path, PathBuf};

use syn::visit::Visit;
use syn::{Macro, Path as SynPath, UseName, UsePath, UseRename, UseTree, VisRestricted, visit};

use crate::diagnostic::Diagnostic;
use crate::file::place::Place;
use crate::file::rs::macro_body::stmts;
use crate::file::rs::{RsFile, position};
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "test-crate-path",
    reason: Some("A `crate::` path in a test stays valid when the test file moves."),
};

pub fn diagnose(path: &Path, file: &RsFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    if !Place::new(path, srcs).in_folder("tests") {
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
        if let Some(first) = path.segments.first()
            && first.ident == "super"
        {
            report_super(self.path, &mut self.diagnostics, first.ident.span());
        }
        visit::visit_path(self, path);
    }

    fn visit_use_tree(&mut self, tree: &UseTree) {
        report_use(tree, self.path, &mut self.diagnostics);
    }

    fn visit_vis_restricted(&mut self, _vis: &VisRestricted) {}

    fn visit_macro(&mut self, mac: &Macro) {
        visit::visit_macro(self, mac);
        for stmt in &stmts(mac) {
            self.visit_stmt(stmt);
        }
    }
}

fn report_use(tree: &UseTree, path: &Path, diagnostics: &mut Vec<Diagnostic>) {
    match tree {
        UseTree::Path(UsePath { ident, .. }) | UseTree::Name(UseName { ident }) | UseTree::Rename(UseRename { ident, .. }) => {
            if ident == "super" {
                report_super(path, diagnostics, ident.span());
            }
        }
        UseTree::Group(group) => {
            for item in &group.items {
                report_use(item, path, diagnostics);
            }
        }
        UseTree::Glob(_) => {}
    }
}

fn report_super(path: &Path, diagnostics: &mut Vec<Diagnostic>, span: proc_macro2::Span) {
    let (line, column) = position(span);
    diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, "A test file uses a `super` path.", "Use a `crate::` path."));
}
