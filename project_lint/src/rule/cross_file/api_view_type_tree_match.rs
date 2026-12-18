// The view file has no file `{path}`.
// Add the file with the same name on the other side, or remove this file.
// Why a lint rule: Each view of the backend has one type file in the frontend with the same name, so a change of a view shows the file to change.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::place::strip_current_dir_components;
use crate::file_tree::SourceFileIndex;
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "api-view-type-tree-match",
    reason: Some("Each view of the backend has one type file in the frontend with the same name, so a change of a view shows the file to change."),
};

pub fn diagnose(files: &SourceFileIndex, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let folders = |parts: &[&str]| -> Vec<PathBuf> {
        let folders = srcs.iter().map(|src| parts.iter().fold(strip_current_dir_components(src), |path, part| path.join(part)));
        folders.filter(|folder| files.has_indexed_files_below(folder)).collect()
    };
    let ajax_views = folders(&["api", "views"]);
    let views = folders(&["view"]);
    let mut diagnostics = Vec::new();
    // A project with only one of the two trees does not have this structure.
    if ajax_views.is_empty() || views.is_empty() {
        return diagnostics;
    }
    check(files, &ajax_views, &views, "ts", "rs", &mut diagnostics);
    check(files, &views, &ajax_views, "rs", "ts", &mut diagnostics);
    diagnostics
}

fn check(files: &SourceFileIndex, from: &[PathBuf], to: &[PathBuf], extension: &str, other: &str, diagnostics: &mut Vec<Diagnostic>) {
    for folder in from {
        for path in files.files_below(folder) {
            let Ok(relative) = path.strip_prefix(folder) else {
                continue;
            };
            // A file with a folder of the same name adjacent to it is a module file.
            if path.extension().is_none_or(|found| found != extension) || files.has_indexed_files_below(&path.with_extension("")) {
                continue;
            }
            let wanted: Vec<PathBuf> = to.iter().map(|other_side| other_side.join(relative).with_extension(other)).collect();
            if wanted.iter().any(|wanted| files.has_file(wanted)) {
                continue;
            }
            let first = wanted.first().map_or_default(|other_file| other_file.display().to_string());
            diagnostics.push(Diagnostic::ian_project_lint(
                Path::new(path),
                1,
                1,
                RULE,
                format!("The view file has no file `{first}`."),
                "Add the file with the same name on the other side, or remove this file.",
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rule::cross_file::tests::tree;

    fn srcs() -> Vec<PathBuf> {
        vec![PathBuf::from("web/src"), PathBuf::from("api/src")]
    }

    #[test]
    fn two_trees_with_the_same_files_pass() {
        let files = tree(&[
            "web/src/api/views/client_view.ts",
            "web/src/api/views/team/member_view.ts",
            "web/src/util/ajax/shared-type.ts",
            "api/src/view.rs",
            "api/src/view/client_view.rs",
            "api/src/view/team.rs",
            "api/src/view/team/member_view.rs",
        ]);
        assert!(diagnose(&files, &srcs()).is_empty());
    }

    #[test]
    fn a_project_with_one_tree_is_not_checked() {
        assert!(diagnose(&tree(&["web/src/api/views/client_view.ts", "api/src/lib.rs"]), &srcs()).is_empty());
        assert!(diagnose(&tree(&["web/src/index.tsx", "api/src/view/client_view.rs"]), &srcs()).is_empty());
    }

    #[test]
    fn a_view_file_with_no_file_on_the_other_side_fails() {
        let files = tree(&[
            "web/src/api/views/client_view.ts",
            "web/src/api/views/policy_view.ts",
            "api/src/view/client_view.rs",
            "api/src/view/account_view.rs",
        ]);
        let found = diagnose(&files, &srcs());
        let problems: Vec<_> = found.iter().map(|item| (item.path.to_str(), item.problem.as_str())).collect();
        assert_eq!(
            problems,
            [
                (Some("web/src/api/views/policy_view.ts"), "The view file has no file `api/src/view/policy_view.rs`."),
                (Some("api/src/view/account_view.rs"), "The view file has no file `web/src/api/views/account_view.ts`."),
            ]
        );
        assert_eq!(found[0].rule.id, "api-view-type-tree-match");
    }
}
