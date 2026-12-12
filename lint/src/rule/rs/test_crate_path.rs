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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rule::rs::tests::with_source;
    use std::path::{Path, PathBuf};

    fn srcs() -> Vec<PathBuf> {
        vec![PathBuf::from("api/src")]
    }

    const SOURCE: &str = "\
use super::helper;
use super::super::app::run;

pub(super) fn sample() {
    let _ = super::other();
    assert!(super::ready());
}
";

    #[test]
    fn a_super_path_in_a_test_file_fails() {
        for path in ["api/src/tests/app.rs", "api/tests/app.rs"] {
            let found = with_source(Path::new(path), SOURCE, &srcs(), diagnose);
            let lines: Vec<_> = found.iter().map(|item| item.line).collect();
            assert_eq!(lines, [1, 2, 5, 6]);
            assert_eq!(found[0].rule.id, "test-crate-path");
            assert_eq!(found[0].problem, "A test file uses a `super` path.");
            assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Use a `crate::` path.");
        }
    }

    #[test]
    fn a_super_path_in_a_source_file_passes() {
        assert!(with_source(Path::new("api/src/app.rs"), SOURCE, &srcs(), diagnose).is_empty());
    }

    #[test]
    fn a_crate_path_in_a_test_file_passes() {
        let source = "\
use crate::app::run;
use crate::tests::helper;

pub(super) fn sample() {
    let _ = crate::app::other();
}
";
        assert!(with_source(Path::new("api/src/tests/app.rs"), source, &srcs(), diagnose).is_empty());
    }
}
