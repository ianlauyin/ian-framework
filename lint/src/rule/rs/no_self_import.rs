// The braces of this `use` contain `self`.
// Import only the module.
// Why a lint rule: One `use` imports one thing. The module path shows the source of each item.

use std::path::{Path, PathBuf};

use syn::visit::Visit;
use syn::{ItemUse, UseTree};

use crate::diagnostic::Diagnostic;
use crate::file::rs::{RsFile, position};
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "no-self-import",
    reason: "One `use` imports one thing. The module path shows the source of each item.",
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
    fn visit_item_use(&mut self, item: &ItemUse) {
        report_use(&item.tree, false, self.path, &mut self.diagnostics);
    }
}

fn report_use(tree: &UseTree, in_braces: bool, path: &Path, diagnostics: &mut Vec<Diagnostic>) {
    match tree {
        UseTree::Path(use_path) => report_use(&use_path.tree, in_braces, path, diagnostics),
        UseTree::Group(group) => {
            for item in &group.items {
                report_use(item, true, path, diagnostics);
            }
        }
        UseTree::Name(name) if in_braces && name.ident == "self" => {
            report_self(path, diagnostics, name.ident.span());
        }
        UseTree::Rename(name) if in_braces && name.ident == "self" => {
            report_self(path, diagnostics, name.ident.span());
        }
        _ => {}
    }
}

fn report_self(path: &Path, diagnostics: &mut Vec<Diagnostic>, span: proc_macro2::Span) {
    let (line, column) = position(span);
    diagnostics.push(Diagnostic::new(
        path,
        line,
        column,
        RULE,
        "The braces of this `use` contain `self`.",
        "Import only the module.",
    ));
}
