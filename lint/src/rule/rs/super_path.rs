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
    reason: Some("A `super::super` path breaks when the module moves."),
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
    diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, "The path uses `super::super`.", "Use a `crate::` path."));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rule::rs::tests::with_source;
    use std::path::Path;

    #[test]
    fn a_crate_path_passes() {
        let source = "\
use super::child::Name;
use crate::child::Name;

fn sample() {
    let _ = \"super::super::Name\";
    super::child();
}
";
        assert!(with_source(Path::new("api/src/child.rs"), source, &[], diagnose).is_empty());
    }

    #[test]
    fn a_super_super_path_fails() {
        let source = "\
use super::super::Name;

fn sample() {
    super::super::child();
}
";
        let found = with_source(Path::new("api/src/child.rs"), source, &[], diagnose);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].line, 1);
        assert_eq!(found[0].rule.id, "super-path");
        assert_eq!(found[0].problem, "The path uses `super::super`.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Use a `crate::` path.");
        assert_eq!(found[1].line, 4);
        assert!(found.iter().all(|item| item.problem == found[0].problem));
        assert!(found.iter().all(|item| item.fix.as_deref().unwrap_or_default() == found[0].fix.as_deref().unwrap_or_default()));
    }

    #[test]
    fn a_super_super_path_in_a_macro_call_fails() {
        let source = "\
fn sample() {
    assert!(super::super::child());
}
";
        let found = with_source(Path::new("api/src/child.rs"), source, &[], diagnose);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].line, 2);
    }
}
