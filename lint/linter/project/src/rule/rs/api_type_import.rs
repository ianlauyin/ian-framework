use std::path::Path;

use syn::Item;
use syn::UseTree;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::case::Case;
use ian_lint_core::file::rs::RsFile;
use ian_lint_core::file::rs::position::SpannedExt as _;
use ian_lint_core::lint::rule::Rule;

use crate::file::rs::RsFileExt as _;

pub const RULE: Rule = Rule {
    id: "api-type-import",
    reason: Some("The comparison of the backend types with the frontend finds the file of a type only from a `crate` path. A type from a relative path is not compared."),
};

pub fn diagnose(path: &Path, file: &RsFile) -> Vec<Diagnostic> {
    if !path.starts_with("src/router/api") && !path.starts_with("src/shared_type") {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    for item in file.items() {
        if let Item::Use(item) = item
            && let UseTree::Path(root) = &item.tree
            && (root.ident == "super" || root.ident == "self")
        {
            for import in type_imports(&root.tree) {
                let (line, column) = import.position();
                diagnostics.push(Diagnostic::ian_lint(
                    path,
                    line,
                    column,
                    RULE,
                    format!("This `use` imports a type with a path that starts with `{}`.", root.ident),
                    "Import the type with its full path, which starts with `crate`.",
                ));
            }
        }
    }
    diagnostics
}

/// Each name in `PascalCase`, and each `*`, because it can import a type.
fn type_imports(tree: &UseTree) -> Vec<&UseTree> {
    match tree {
        UseTree::Path(parent) => type_imports(&parent.tree),
        UseTree::Group(group) => group.items.iter().flat_map(type_imports).collect(),
        UseTree::Name(import) if !Case::Pascal.matches(&import.ident.to_string()) => Vec::new(),
        UseTree::Rename(import) if !Case::Pascal.matches(&import.ident.to_string()) => Vec::new(),
        UseTree::Name(_) | UseTree::Rename(_) | UseTree::Glob(_) => vec![tree],
    }
}
