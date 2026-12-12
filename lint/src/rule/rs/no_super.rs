// The path uses `super`.
// Use a `crate::` path.
// Why a lint rule: A `crate::` path stays valid when the file moves, and it gives the full place of the item.

use std::path::{Path, PathBuf};

use syn::visit::Visit;
use syn::{Macro, Path as SynPath, UseTree, VisRestricted, visit};

use crate::diagnostic::Diagnostic;
use crate::file::rs::macro_body::stmts;
use crate::file::rs::{RsFile, position};
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "no-super",
    reason: Some("A `crate::` path stays valid when the file moves, and it gives the full place of the item."),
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
    fn visit_path(&mut self, path: &SynPath) {
        if let Some(first) = path.segments.first()
            && first.ident == "super"
        {
            self.report(first.ident.span());
        }
        visit::visit_path(self, path);
    }

    fn visit_use_tree(&mut self, tree: &UseTree) {
        self.report_use(tree);
    }

    // `pub(super)` is not a path to an item.
    fn visit_vis_restricted(&mut self, _vis: &VisRestricted) {}

    fn visit_macro(&mut self, mac: &Macro) {
        visit::visit_macro(self, mac);
        for stmt in &stmts(mac) {
            self.visit_stmt(stmt);
        }
    }
}

impl Pass<'_> {
    fn report_use(&mut self, tree: &UseTree) {
        match tree {
            UseTree::Path(use_path) => {
                if use_path.ident == "super" {
                    self.report(use_path.ident.span());
                }
            }
            UseTree::Name(name) => {
                if name.ident == "super" {
                    self.report(name.ident.span());
                }
            }
            UseTree::Rename(name) => {
                if name.ident == "super" {
                    self.report(name.ident.span());
                }
            }
            UseTree::Group(group) => {
                for item in &group.items {
                    self.report_use(item);
                }
            }
            UseTree::Glob(_) => {}
        }
    }

    fn report(&mut self, span: proc_macro2::Span) {
        let (line, column) = position(span);
        self.diagnostics
            .push(Diagnostic::ian_lint(self.path, line, column, RULE, "The path uses `super`.", "Use a `crate::` path."));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rule::rs::tests::with_source;

    #[test]
    fn a_crate_path_and_a_restricted_visibility_pass() {
        let source = "use crate::model::Client;\npub(super) fn run() -> crate::model::Client {\n    self::make()\n}\n";
        assert!(with_source(Path::new("api/src/router/api.rs"), source, &[], diagnose).is_empty());
    }

    #[test]
    fn a_super_path_fails_in_each_file() {
        let source = "use super::model::Client;\nfn run() {\n    super::make();\n    check!(super::other());\n}\n";
        for path in ["api/src/router/api.rs", "api/tests/router.rs"] {
            let found = with_source(Path::new(path), source, &[], diagnose);
            let lines: Vec<_> = found.iter().map(|item| item.line).collect();
            assert_eq!(lines, [1, 3, 4], "{path}");
            assert_eq!(found[0].rule.id, "no-super");
        }
    }
}
