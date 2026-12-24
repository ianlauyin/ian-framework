use std::path::Path;
use std::path::PathBuf;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file_tree::FileTree;
use ian_lint_core::lint::rule::Rule;

use crate::project_structure::ajax_pair::has_source;
use crate::project_structure::ajax_pair::is_source;

pub const RULE: Rule = Rule {
    id: "ajax-view-tree",
    reason: Some("Each view of the backend has one type file in the frontend with the same name, so a change of a view shows the file to change."),
};

pub fn diagnose(_root: &Path, frontend: &FileTree, backend: &FileTree) -> Vec<Diagnostic> {
    let ajax_view = Path::new("src/util/ajax/view");
    let view = Path::new("src/view");
    let mut diagnostics = Vec::new();
    // A project with only one of the two trees does not have this structure.
    if !has_source(frontend, ajax_view) || !has_source(backend, view) {
        return diagnostics;
    }
    for (path, rs_path) in files_without_pair((frontend, ajax_view, "ts"), (backend, view, "rs")) {
        diagnostics.push(Diagnostic::ian_lint(
            path,
            1,
            1,
            RULE,
            format!("The view file has no backend view `backend/{}`.", rs_path.display()),
            "Give the file the path of a backend view, or remove it.",
        ));
    }
    for (path, ts_path) in files_without_pair((backend, view, "rs"), (frontend, ajax_view, "ts")) {
        diagnostics.push(Diagnostic::ian_lint(
            ajax_view,
            1,
            1,
            RULE,
            format!("The folder has no file `{}` for the backend view `backend/{}`.", ts_path.display(), path.display()),
            "Add the file with the types of the backend view.",
        ));
    }
    diagnostics
}

/// The files of a side, the folder of its views, and the extension of a view file.
type Views<'a> = (&'a FileTree, &'a Path, &'a str);

/// Each view file of `from` that has no file with the same path in `to`, and the path of the file that is absent.
fn files_without_pair<'a>(from: Views<'a>, to: Views) -> Vec<(&'a Path, PathBuf)> {
    let (files, folder, extension) = from;
    let (other_files, other_folder, other_extension) = to;
    let mut found = Vec::new();
    for path in files.files_below(folder) {
        let Ok(relative) = path.strip_prefix(folder) else { continue };
        // A file with a folder of the same name adjacent to it is a module file.
        if !is_source(path) || path.extension().is_none_or(|ending| ending != extension) || has_source(files, &path.with_extension("")) {
            continue;
        }
        let wanted = other_folder.join(relative).with_extension(other_extension);
        if !other_files.has_file(&wanted) {
            found.push((path, wanted));
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use ian_lint_core::file::File;

    use super::diagnose;

    use crate::project_structure::tests::check;
    use crate::tests::tree;

    #[test]
    fn two_trees_with_the_same_files_pass() {
        let files = tree(&[
            "src/util/ajax/view/client_view.ts",
            "src/util/ajax/view/team/member_view.ts",
            "src/util/ajax/shared-type.ts",
            "backend/src/view.rs",
            "backend/src/view/client_view.rs",
            "backend/src/view/team.rs",
            "backend/src/view/team/member_view.rs",
        ]);
        assert!(check(diagnose, &files).is_empty());
    }

    #[test]
    fn a_project_with_one_tree_is_not_checked() {
        assert!(check(diagnose, &tree(&["src/util/ajax/view/client_view.ts", "backend/src/lib.rs"])).is_empty());
        assert!(check(diagnose, &tree(&["src/index.tsx", "backend/src/view/client_view.rs"])).is_empty());
    }

    #[test]
    fn each_error_is_in_the_frontend() {
        let files = tree(&[
            "src/util/ajax/view/client_view.ts",
            "src/util/ajax/view/policy_view.ts",
            "backend/src/view/client_view.rs",
            "backend/src/view/account_view.rs",
        ]);
        let found = check(diagnose, &files);
        let problems: Vec<_> = found.iter().map(|item| (item.path.to_str(), item.problem.as_str())).collect();
        assert_eq!(
            problems,
            [
                (Some("src/util/ajax/view/policy_view.ts"), "The view file has no backend view `backend/src/view/policy_view.rs`."),
                (
                    Some("src/util/ajax/view"),
                    "The folder has no file `src/util/ajax/view/account_view.ts` for the backend view `backend/src/view/account_view.rs`."
                ),
            ]
        );
        assert_eq!(found[0].rule.id, "ajax-view-tree");
    }

    #[test]
    fn a_file_that_no_rule_reads_is_not_checked() {
        let mut files = tree(&[
            "src/util/ajax/view/client_view.ts",
            "src/util/ajax/view/global.d.ts",
            "backend/src/view/client_view.rs",
            "backend/src/view/account_view.rs",
        ]);
        files.files.insert(Path::new("backend/src/view/account_view/README.md").to_path_buf(), File::Other.into());
        let found = check(diagnose, &files);
        let paths: Vec<_> = found.iter().map(|item| item.path.to_str()).collect();
        assert_eq!(paths, [Some("src/util/ajax/view")]);

        let mut one_tree = tree(&["src/util/ajax/view/client_view.ts", "backend/src/lib.rs"]);
        one_tree.files.insert(Path::new("backend/src/view/README.md").to_path_buf(), File::Other.into());
        assert!(check(diagnose, &one_tree).is_empty());
    }
}
