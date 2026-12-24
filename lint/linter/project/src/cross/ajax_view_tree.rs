use std::path::PathBuf;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file_tree::FileTree;
use ian_lint_core::lint::rule::Rule;

use crate::cross::ajax_pair::has_source;
use crate::cross::ajax_pair::is_source;

pub const RULE: Rule = Rule {
    id: "ajax-view-tree",
    reason: Some("Each view of the backend has one type file in the frontend with the same name, so a change of a view shows the file to change."),
};

pub fn diagnose(files: &FileTree, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let folders = |parts: &str| -> Vec<PathBuf> { srcs.iter().map(|src| src.join(parts)).filter(|folder| has_source(files, folder)).collect() };
    let ajax_views = folders("util/ajax/view");
    let views = folders("view");
    let mut diagnostics = Vec::new();
    // A project with only one of the two trees does not have this structure.
    if ajax_views.is_empty() || views.is_empty() {
        return diagnostics;
    }
    check(files, &ajax_views, &views, "ts", "rs", &mut diagnostics);
    check(files, &views, &ajax_views, "rs", "ts", &mut diagnostics);
    diagnostics
}

fn check(files: &FileTree, from: &[PathBuf], to: &[PathBuf], extension: &str, other: &str, diagnostics: &mut Vec<Diagnostic>) {
    for folder in from {
        for path in files.files_below(folder) {
            let Ok(relative) = path.strip_prefix(folder) else { continue };
            // A file with a folder of the same name adjacent to it is a module file.
            if !is_source(path) || path.extension().is_none_or(|found| found != extension) || has_source(files, &path.with_extension("")) {
                continue;
            }
            let wanted: Vec<PathBuf> = to.iter().map(|other_side| other_side.join(relative).with_extension(other)).collect();
            if wanted.iter().any(|wanted| files.has_file(wanted)) {
                continue;
            }
            let first = wanted.first().map_or_default(|other_file| other_file.display().to_string());
            diagnostics.push(Diagnostic::ian_lint(
                path,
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
    use std::path::Path;
    use std::path::PathBuf;

    use ian_lint_core::file::File;

    use super::diagnose;

    use crate::tests::tree;

    fn srcs() -> Vec<PathBuf> {
        vec![PathBuf::from("web/src"), PathBuf::from("api/src")]
    }

    #[test]
    fn two_trees_with_the_same_files_pass() {
        let files = tree(&[
            "web/src/util/ajax/view/client_view.ts",
            "web/src/util/ajax/view/team/member_view.ts",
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
        assert!(diagnose(&tree(&["web/src/util/ajax/view/client_view.ts", "api/src/lib.rs"]), &srcs()).is_empty());
        assert!(diagnose(&tree(&["web/src/index.tsx", "api/src/view/client_view.rs"]), &srcs()).is_empty());
    }

    #[test]
    fn a_view_file_with_no_file_on_the_other_side_fails() {
        let files = tree(&[
            "web/src/util/ajax/view/client_view.ts",
            "web/src/util/ajax/view/policy_view.ts",
            "api/src/view/client_view.rs",
            "api/src/view/account_view.rs",
        ]);
        let found = diagnose(&files, &srcs());
        let problems: Vec<_> = found.iter().map(|item| (item.path.to_str(), item.problem.as_str())).collect();
        assert_eq!(
            problems,
            [
                (Some("web/src/util/ajax/view/policy_view.ts"), "The view file has no file `api/src/view/policy_view.rs`."),
                (Some("api/src/view/account_view.rs"), "The view file has no file `web/src/util/ajax/view/account_view.ts`."),
            ]
        );
        assert_eq!(found[0].rule.id, "ajax-view-tree");
    }

    #[test]
    fn the_src_folder_of_the_other_side_is_a_path_from_the_root() {
        let files = tree(&["src/view/client_view.rs", "src/view/account_view.rs", "../frontend/src/util/ajax/view/client_view.ts"]);
        let found = diagnose(&files, &[PathBuf::from("src"), PathBuf::from("../frontend/src")]);
        let problems: Vec<_> = found.iter().map(|item| (item.path.to_str(), item.problem.as_str())).collect();
        assert_eq!(
            problems,
            [(Some("src/view/account_view.rs"), "The view file has no file `../frontend/src/util/ajax/view/account_view.ts`.")]
        );
    }

    #[test]
    fn a_file_that_no_rule_reads_is_not_checked() {
        let mut files = tree(&[
            "web/src/util/ajax/view/client_view.ts",
            "web/src/util/ajax/view/global.d.ts",
            "api/src/view/client_view.rs",
            "api/src/view/account_view.rs",
        ]);
        files.files.insert(Path::new("api/src/view/account_view/README.md").to_path_buf(), File::Other.into());
        let found = diagnose(&files, &srcs());
        let paths: Vec<_> = found.iter().map(|item| item.path.to_str()).collect();
        assert_eq!(paths, [Some("api/src/view/account_view.rs")]);

        let mut one_tree = tree(&["web/src/util/ajax/view/client_view.ts", "api/src/lib.rs"]);
        one_tree.files.insert(Path::new("api/src/view/README.md").to_path_buf(), File::Other.into());
        assert!(diagnose(&one_tree, &srcs()).is_empty());
    }
}
