// This `use` gives an alias to an `ian_framework_rs` item.
// Import the item with its name.
// Why a lint rule: A framework item has the same name in each file.

use std::path::{Path, PathBuf};

use syn::visit::Visit;
use syn::{ItemUse, UseTree};

use crate::diagnostic::Diagnostic;
use crate::file::rs::{RsFile, position};
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "no-framework-alias",
    reason: Some("A framework item has the same name in each file."),
};

pub fn diagnose(path: &Path, file: &RsFile, _srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let mut pass = Pass { path, diagnostics: Vec::new() };
    pass.visit_file(&file.ast);
    pass.diagnostics
}

struct Pass<'a> {
    path: &'a Path,
    diagnostics: Vec<Diagnostic>,
}

impl Visit<'_> for Pass<'_> {
    fn visit_item_use(&mut self, item: &ItemUse) {
        if let UseTree::Path(use_path) = &item.tree
            && use_path.ident == "ian_framework_rs"
        {
            report_use(&use_path.tree, self.path, &mut self.diagnostics);
        }
    }
}

fn report_use(tree: &UseTree, path: &Path, diagnostics: &mut Vec<Diagnostic>) {
    match tree {
        UseTree::Path(use_path) => report_use(&use_path.tree, path, diagnostics),
        UseTree::Group(group) => {
            for item in &group.items {
                report_use(item, path, diagnostics);
            }
        }
        UseTree::Rename(name) => {
            if name.rename == "_" {
                return;
            }
            let (line, column) = position(name.rename.span());
            diagnostics.push(Diagnostic::ian_lint(
                path,
                line,
                column,
                RULE,
                "This `use` gives an alias to an `ian_framework_rs` item.",
                "Import the item with its name.",
            ));
        }
        UseTree::Name(_) | UseTree::Glob(_) => {}
    }
}
