use std::path::Path;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::path::PathExt as _;
use ian_lint_core::file_tree::FileTree;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "no-lone-index",
    reason: Some("A folder with one file adds a level to the path and gives no information."),
};

pub fn diagnose(_root: &Path, files: &FileTree) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for (path, _) in files.files() {
        if !path.starts_with("src") || !path.ends_with("index.tsx") {
            continue;
        }
        let Some(dir) = path.parent() else { continue };
        let folder = dir.name().unwrap_or_default();
        // `file-name` and `component-folder` do not permit `page/about.tsx` for the page `About`.
        if !folder.starts_with(|first: char| first.is_ascii_uppercase()) || files.files_below(dir).len() > 1 {
            continue;
        }
        let problem = format!("`index.tsx` is the only file in the folder `{folder}`.");
        let fix = format!("Move the file to `{folder}.tsx` in the parent folder, and update its relative imports.");
        diagnostics.push(Diagnostic::ian_lint(path, 1, 1, RULE, problem, fix));
    }
    diagnostics
}
