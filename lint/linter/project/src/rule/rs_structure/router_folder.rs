use std::path::Path;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::path::PathExt as _;
use ian_lint_core::file_tree::FileTree;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "router-folder",
    reason: Some("Each feature of the API is one file, so its routes, its handlers, and its JSON types are in one place."),
};

pub fn diagnose(files: &FileTree) -> Vec<Diagnostic> {
    let api = Path::new("src/router/api");
    let mut diagnostics = Vec::new();
    for folder in files.dirs() {
        if folder.parent() != Some(api) {
            continue;
        }
        // The tree has all the files of the package, and only a Rust file makes a folder a part of the router.
        if !files.files_below(folder).iter().any(|path| path.extension().is_some_and(|extension| extension == "rs")) {
            continue;
        }
        let name = folder.name().unwrap_or_default();
        diagnostics.push(Diagnostic::ian_lint(
            folder,
            1,
            1,
            RULE,
            format!("The API router has the folder `{name}`."),
            "Put the routes, the handlers, and the JSON types of each feature in one file directly in `src/router/api`.",
        ));
    }
    diagnostics
}
