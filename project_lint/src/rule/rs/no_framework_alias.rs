// This `use` gives an alias to an `ian_framework_backend` item.
// Import the item with its name.
// Why a lint rule: A framework item has the same name in each file.

use std::path::{Path, PathBuf};

use syn::visit::Visit;
use syn::{ItemUse, UseTree};

use crate::diagnostic::Diagnostic;
use crate::file::rs::{ParsedRustFile, position};
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "no-framework-alias",
    reason: Some("A framework item has the same name in each file."),
};

pub fn diagnose(path: &Path, file: &ParsedRustFile, _srcs: &[PathBuf]) -> Vec<Diagnostic> {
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
            && use_path.ident == "ian_framework_backend"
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
            diagnostics.push(Diagnostic::ian_project_lint(
                path,
                line,
                column,
                RULE,
                "This `use` gives an alias to an `ian_framework_backend` item.",
                "Import the item with its name.",
            ));
        }
        UseTree::Name(_) | UseTree::Glob(_) => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rule::rs::tests::with_source;
    use std::path::Path;

    #[test]
    fn a_framework_import_with_no_alias_passes() {
        let source = "\
use ian_framework_backend::http::middleware;
use ian_framework_backend::app_error::{AppError, Severity};
use ian_framework_backend::logging::Layer as _;
use axum::middleware as layers;
";
        assert!(with_source(Path::new("api/src/app.rs"), source, &[], diagnose).is_empty());
    }

    #[test]
    fn a_framework_import_with_an_alias_fails() {
        let source = "\
use ian_framework_backend::http::middleware as framework_middleware;
use ian_framework_backend::app_error::{AppError as Error, Severity};
";
        let found = with_source(Path::new("api/src/app.rs"), source, &[], diagnose);
        let lines: Vec<_> = found.iter().map(|item| item.line).collect();
        assert_eq!(lines, [1, 2]);
        assert_eq!(found[0].rule.id, "no-framework-alias");
        assert_eq!(found[0].problem, "This `use` gives an alias to an `ian_framework_backend` item.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Import the item with its name.");
    }
}
