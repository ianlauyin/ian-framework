use std::path::Path;

use syn::parse::Parser as _;
use syn::punctuated::Punctuated;
use syn::visit::Visit;
use syn::{Block, Expr, Ident, Macro, Path as SynPath, Token, UseTree, visit};

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::rs::RsFile;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "ops-import",
    reason: Some("Only the ops router uses the code in the `ops` module."),
};

pub fn diagnose(path: &Path, file: &RsFile) -> Vec<Diagnostic> {
    if path.starts_with("src/ops") || path == Path::new("src/ops.rs") || path == Path::new("src/main.rs") {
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
        if let Ok(exprs) = Punctuated::<Expr, Token![,]>::parse_terminated.parse2(mac.tokens.clone()) {
            for expr in &exprs {
                self.visit_expr(expr);
            }
        } else if let Ok(stmts) = Block::parse_within.parse2(mac.tokens.clone()) {
            for stmt in &stmts {
                self.visit_stmt(stmt);
            }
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
    let start = second.span().start();
    diagnostics.push(Diagnostic::ian_lint(
        path,
        start.line as u32,
        start.column as u32 + 1,
        RULE,
        "A `crate::ops` path is outside the `ops` module.",
        "Move the code into the `ops` module, or move the shared item out of it.",
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rs::tests::with_source;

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
        for path in ["src/router.rs", "src/state.rs"] {
            let found = with_source(Path::new(path), SOURCE, diagnose);
            let lines: Vec<_> = found.iter().map(|item| item.line).collect();
            assert_eq!(lines, [1, 2, 3, 6, 7]);
            assert_eq!(found[0].rule.id, "ops-import");
            assert_eq!(found[0].problem, "A `crate::ops` path is outside the `ops` module.");
            assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Move the code into the `ops` module, or move the shared item out of it.");
        }
    }

    #[test]
    fn an_ops_path_in_an_allowed_file_passes() {
        for path in ["src/ops/router.rs", "src/ops.rs", "src/main.rs"] {
            assert!(with_source(Path::new(path), SOURCE, diagnose).is_empty());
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
        assert!(with_source(Path::new("src/state.rs"), source, diagnose).is_empty());
    }
}
