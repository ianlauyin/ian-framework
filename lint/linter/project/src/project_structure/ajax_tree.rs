use std::path::Path;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::path::PathExt as _;
use ian_lint_core::file_tree::FileTree;
use ian_lint_core::lint::rule::Rule;

use crate::project_structure::ajax_pair::has_source;
use crate::project_structure::ajax_pair::is_source;

pub const RULE: Rule = Rule {
    id: "ajax-tree",
    reason: Some("The ajax tree matches the router tree, so the path of a call gives its handler."),
};

pub fn diagnose(_root: &Path, frontend: &FileTree, backend: &FileTree) -> Vec<Diagnostic> {
    let router = Path::new("src/router/api");
    let api = Path::new("src/util/ajax/api");
    let mut diagnostics = Vec::new();
    // A project with no API router does not have this structure.
    if !has_source(backend, router) {
        return diagnostics;
    }
    for file in frontend.files_below(api) {
        let Ok(relative) = file.strip_prefix(api) else { continue };
        if !is_source(file) || !file.name().is_some_and(|name| name.ends_with(".ts")) {
            continue;
        }
        // A file with a folder of the same name adjacent to it is a module file, not a handler file.
        let has_handler = relative
            .ancestors()
            .any(|place| backend.has_file(&router.join(place.with_extension("rs"))) && !has_source(backend, &router.join(place.with_extension(""))));
        if has_handler {
            continue;
        }
        diagnostics.push(Diagnostic::ian_lint(
            file,
            1,
            1,
            RULE,
            format!("The ajax file has no handler file `backend/{}`.", router.join(relative.with_extension("rs")).display()),
            "Give the ajax file the path of the handler file, or put it in a folder with the path of the handler file.",
        ));
    }
    diagnostics
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use ian_lint_core::file::File;

    use super::diagnose;

    use crate::project_structure::tests::check;
    use crate::tests::tree;

    #[test]
    fn an_ajax_tree_that_matches_the_router_tree_passes() {
        let files = tree(&[
            "src/util/ajax/shared-types.ts",
            "src/util/ajax/other/call.ts",
            "src/util/ajax/api/account/login.ts",
            "src/util/ajax/api/team/member/invite.ts",
            "backend/src/router/api.rs",
            "backend/src/router/api/account.rs",
            "backend/src/router/api/account/login.rs",
            "backend/src/router/api/account/logout.rs",
            "backend/src/router/api/team/member/invite.rs",
        ]);
        assert!(check(diagnose, &files).is_empty());
    }

    #[test]
    fn an_ajax_file_in_the_folder_of_a_handler_file_passes() {
        let files = tree(&[
            "src/util/ajax/api/client/create.ts",
            "src/util/ajax/api/client/policy/list.ts",
            "backend/src/router/api.rs",
            "backend/src/router/api/client.rs",
        ]);
        assert!(check(diagnose, &files).is_empty());
    }

    #[test]
    fn a_project_with_no_api_router_passes() {
        let files = tree(&["src/util/ajax/api/account/login.ts", "backend/src/lib.rs"]);
        assert!(check(diagnose, &files).is_empty());
    }

    #[test]
    fn an_ajax_file_without_a_handler_file_fails() {
        let files = tree(&[
            "src/util/ajax/api/account/login.ts",
            "src/util/ajax/api/public/account/logout.ts",
            "src/util/ajax/api/account.ts",
            "backend/src/router/api/account.rs",
            "backend/src/router/api/account/login.rs",
            "backend/src/router/api/account/logout.rs",
        ]);
        let found = check(diagnose, &files);
        let problems: Vec<_> = found.iter().map(|item| (item.path.to_str(), item.problem.as_str())).collect();
        assert_eq!(
            problems,
            [
                (Some("src/util/ajax/api/account.ts"), "The ajax file has no handler file `backend/src/router/api/account.rs`."),
                (
                    Some("src/util/ajax/api/public/account/logout.ts"),
                    "The ajax file has no handler file `backend/src/router/api/public/account/logout.rs`."
                ),
            ]
        );
        assert_eq!(found[0].rule.id, "ajax-tree");
        assert_eq!(
            found[0].fix.as_deref().unwrap_or_default(),
            "Give the ajax file the path of the handler file, or put it in a folder with the path of the handler file."
        );
    }

    #[test]
    fn the_src_folder_of_the_other_side_is_a_path_from_the_root() {
        let files = tree(&["src/util/ajax/api/account.ts", "src/util/ajax/api/team.ts", "backend/src/router/api/account.rs"]);
        let found = check(diagnose, &files);
        let problems: Vec<_> = found.iter().map(|item| (item.path.to_str(), item.problem.as_str())).collect();
        assert_eq!(problems, [(Some("src/util/ajax/api/team.ts"), "The ajax file has no handler file `backend/src/router/api/team.rs`.")]);
    }

    #[test]
    fn a_file_that_no_rule_reads_is_not_checked() {
        let mut files = tree(&["src/util/ajax/api/client/create.ts", "src/util/ajax/api/global.d.ts", "backend/src/router/api/client.rs"]);
        files.files.insert(Path::new("backend/src/router/api/client/README.md").to_path_buf(), File::Other.into());
        assert!(check(diagnose, &files).is_empty());

        let mut no_router = tree(&["src/util/ajax/api/account/login.ts", "backend/src/lib.rs"]);
        no_router.files.insert(Path::new("backend/src/router/api/README.md").to_path_buf(), File::Other.into());
        assert!(check(diagnose, &no_router).is_empty());
    }
}
