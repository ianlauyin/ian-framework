use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::path::Path;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::path::PathExt as _;
use ian_lint_core::file_tree::FileTree;
use ian_lint_core::lint::rule::Rule;

use crate::file::path::FePathExt as _;

pub const RULE: Rule = Rule {
    id: "unique-page-name",
    reason: Some("Each page has its own name, so its root selector and its context name cannot clash with a different page."),
};

pub fn diagnose(files: &FileTree) -> Vec<Diagnostic> {
    let mut by_name: BTreeMap<String, BTreeSet<&Path>> = BTreeMap::new();
    for (path, _) in files.files() {
        let Some(page_folder) = path.page() else { continue };
        let Ok(relative) = page_folder.strip_prefix("src/page") else { continue };
        let name = if relative.as_os_str().is_empty() {
            "main".to_owned()
        } else {
            let Some(name) = page_folder.name() else { continue };
            name.to_owned()
        };
        by_name.entry(name).or_default().insert(page_folder);
    }

    let mut diagnostics = Vec::new();
    for (name, folders) in by_name {
        let mut iter = folders.into_iter();
        let Some(first) = iter.next() else { continue };
        for duplicate in iter {
            let problem = format!("The page `{}` has the same name `{name}` as `{}`.", duplicate.display(), first.display());
            let fix = "Rename one of the page folders so each page has its own name.".to_owned();
            diagnostics.push(Diagnostic::ian_lint(duplicate, 1, 1, RULE, problem, fix));
        }
    }
    diagnostics
}
