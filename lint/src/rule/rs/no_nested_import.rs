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
    reason: Some("A `use` with one path is easy to read, to sort, and to change."),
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
        if is_nested(&item.tree) {
            let (line, column) = position(item.span());
            self.diagnostics.push(Diagnostic::ian_lint(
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
        UseTree::Group(group) => group.items.iter().any(|item| matches!(item, UseTree::Path(_) | UseTree::Group(_))),
        UseTree::Name(_) | UseTree::Rename(_) | UseTree::Glob(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rule::rs::tests::with_source;
    use std::path::Path;

    #[test]
    fn an_import_with_only_names_in_braces_passes() {
        let source = "\
use ian_framework_rs::SessionConfig;
use ian_framework_rs::auth::{SessionConfig as Config, SessionStore};
use std::fmt::*;
";
        assert!(with_source(Path::new("api/src/name.rs"), source, &[], diagnose).is_empty());
    }

    #[test]
    fn an_import_with_a_nested_path_fails() {
        let source = "\
use ian_framework_rs::{auth::{SessionConfig, SessionStore}};
use std::{fmt, path::Path};
use {std::fmt::Debug};

fn sample() {
    use std::{fs::File};
}
";
        let found = with_source(Path::new("api/src/name.rs"), source, &[], diagnose);
        let lines: Vec<_> = found.iter().map(|item| item.line).collect();
        assert_eq!(lines, vec![1, 2, 3, 6]);
        assert_eq!(found[0].rule.id, "no-nested-import");
        assert_eq!(found[0].problem, "The braces of this `use` contain a path or braces.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Write one `use` for each path. Put only names in the braces.");
        assert!(found.iter().all(|item| item.problem == found[0].problem));
        assert!(found.iter().all(|item| item.fix.as_deref().unwrap_or_default() == found[0].fix.as_deref().unwrap_or_default()));
    }
}
