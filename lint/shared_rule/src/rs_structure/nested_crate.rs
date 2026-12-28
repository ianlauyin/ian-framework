use std::path::Path;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::path::PathExt as _;
use ian_lint_core::file_tree::FileTree;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "nested-crate",
    reason: Some("The crates of the workspace are adjacent folders, so each crate is easy to find and the linter checks it one time."),
};

pub fn diagnose(files: &FileTree) -> Vec<Diagnostic> {
    let manifest = Path::new("Cargo.toml");
    let nested = files.files().filter(|(path, _)| path.name() == Some("Cargo.toml") && *path != manifest);
    nested
        .map(|(path, _)| {
            let folder = path.parent().unwrap_or(path).display();
            let fix = "Move the crate to a folder next to this crate, and add it to the members of the workspace.";
            Diagnostic::ian_lint(path, 1, 1, RULE, format!("The crate `{folder}` is inside a crate."), fix)
        })
        .collect()
}
