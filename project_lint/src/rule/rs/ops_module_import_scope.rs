// A `crate::ops` path is outside the `ops` module.
// Move the code into the `ops` module, or move the shared item out of it.
// Why a lint rule: Only the ops router uses the code in the `ops` module.

use std::path::{Path, PathBuf};

use syn::visit::Visit;
use syn::{Ident, Macro, Path as SynPath, UseTree, visit};

use crate::diagnostic::Diagnostic;
use crate::file::place::PackageRelativePath;
use crate::file::rs::macro_body::parse_macro_statements;
use crate::file::rs::{ParsedRustFile, position};
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "ops-module-import-scope",
    reason: Some("Only the ops router uses the code in the `ops` module."),
};

pub fn diagnose(path: &Path, file: &ParsedRustFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let place = PackageRelativePath::new(path, srcs);
    if place.in_folder("ops") || place.is_file("ops.rs") || place.is_file("main.rs") || place.in_folder("tests") {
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
        let mut segments = path.segments.iter();
        if let (Some(first), Some(second)) = (segments.next(), segments.next()) {
            report_pair(&first.ident, &second.ident, self.path, &mut self.diagnostics);
        }
        visit::visit_path(self, path);
    }

    fn visit_use_tree(&mut self, tree: &UseTree) {
        if let UseTree::Path(use_path) = tree
            && use_path.ident == "crate"
        {
            report_use(&use_path.ident, &use_path.tree, self.path, &mut self.diagnostics);
        }
    }

    fn visit_macro(&mut self, mac: &Macro) {
        visit::visit_macro(self, mac);
        for stmt in &parse_macro_statements(mac) {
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
    diagnostics.push(Diagnostic::ian_project_lint(
        path,
        line,
        column,
        RULE,
        "A `crate::ops` path is outside the `ops` module.",
        "Move the code into the `ops` module, or move the shared item out of it.",
    ));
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
use crate::ops::state::OpsState;
use crate::ops;
use crate::{db, ops as admin};

fn run() {
    let _ = crate::ops::router::router();
    assert!(crate::ops::ready());
}
";

    #[test]
    fn an_ops_path_outside_the_ops_module_fails() {
        for path in ["api/src/router.rs", "api/src/state.rs"] {
            let found = with_source(Path::new(path), SOURCE, &srcs(), diagnose);
            let lines: Vec<_> = found.iter().map(|item| item.line).collect();
            assert_eq!(lines, [1, 2, 3, 6, 7]);
            assert_eq!(found[0].rule.id, "ops-module-import-scope");
            assert_eq!(found[0].problem, "A `crate::ops` path is outside the `ops` module.");
            assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Move the code into the `ops` module, or move the shared item out of it.");
        }
    }

    #[test]
    fn an_ops_path_in_an_allowed_file_passes() {
        for path in ["api/src/ops/router.rs", "api/src/ops.rs", "api/src/main.rs", "api/src/tests/ops/state.rs"] {
            assert!(with_source(Path::new(path), SOURCE, &srcs(), diagnose).is_empty());
        }
    }

    #[test]
    fn a_path_that_is_not_the_ops_module_passes() {
        let source = "\
use crate::db::ops;
use crate::options::Options;

fn run() {
    let _ = ops::run();
}
";
        assert!(with_source(Path::new("api/src/state.rs"), source, &srcs(), diagnose).is_empty());
    }
}
