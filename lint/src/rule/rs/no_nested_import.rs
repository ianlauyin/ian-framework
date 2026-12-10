// The braces of this `use` contain a path or braces.
// Write one `use` for each path. Put only names in the braces.
// Why a lint rule: A `use` with one path is easy to read, to sort, and to change.

use std::path::{Path, PathBuf};

use syn::spanned::Spanned as _;
use syn::visit::Visit;
use syn::{ItemUse, UseTree};

use crate::diagnostic::Diagnostic;
use crate::file::rs::{RsFile, position};
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "no-nested-import",
    reason: "A `use` with one path is easy to read, to sort, and to change.",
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
        if is_nested(&item.tree) {
            let (line, column) = position(item.span());
            self.diagnostics.push(Diagnostic::new(
                self.path,
                line,
                column,
                RULE,
                "The braces of this `use` contain a path or braces.",
                "Write one `use` for each path. Put only names in the braces.",
            ));
        }
    }
}

fn is_nested(tree: &UseTree) -> bool {
    match tree {
        UseTree::Path(use_path) => is_nested(&use_path.tree),
        UseTree::Group(group) => group
            .items
            .iter()
            .any(|item| matches!(item, UseTree::Path(_) | UseTree::Group(_))),
        UseTree::Name(_) | UseTree::Rename(_) | UseTree::Glob(_) => false,
    }
}
