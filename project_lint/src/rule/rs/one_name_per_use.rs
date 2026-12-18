// This `use` has braces.
// Write one `use` for each name.
// Why a lint rule: A `use` with one name is one line to add, to remove, and to find.

use std::path::{Path, PathBuf};

use syn::spanned::Spanned as _;
use syn::visit::Visit;
use syn::{ItemUse, UseTree};

use crate::diagnostic::Diagnostic;
use crate::file::rs::{ParsedRustFile, position};
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "one-name-per-use",
    reason: Some("A `use` with one name is one line to add, to remove, and to find."),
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
        if has_braces(&item.tree) {
            let (line, column) = position(item.span());
            self.diagnostics
                .push(Diagnostic::ian_project_lint(self.path, line, column, RULE, "This `use` has braces.", "Write one `use` for each name."));
        }
    }
}

fn has_braces(tree: &UseTree) -> bool {
    match tree {
        UseTree::Path(use_path) => has_braces(&use_path.tree),
        UseTree::Group(_) => true,
        UseTree::Name(_) | UseTree::Rename(_) | UseTree::Glob(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rule::rs::tests::with_source;

    #[test]
    fn a_use_with_one_name_passes() {
        let source = "use std::path::Path;\nuse std::fmt::Write as _;\nuse crate::model::*;\nfn run() {\n    use std::fs;\n}\n";
        assert!(with_source(Path::new("api/src/app.rs"), source, &[], diagnose).is_empty());
    }

    #[test]
    fn a_use_with_braces_fails() {
        let source = "use std::path::{Path, PathBuf};\nuse std::{fs};\nfn run() {\n    use std::fmt::{self};\n}\n";
        let found = with_source(Path::new("api/tests/app.rs"), source, &[], diagnose);
        let lines: Vec<_> = found.iter().map(|item| item.line).collect();
        assert_eq!(lines, [1, 2, 4]);
        assert_eq!(found[0].rule.id, "one-name-per-use");
        assert_eq!(found[0].problem, "This `use` has braces.");
    }
}
