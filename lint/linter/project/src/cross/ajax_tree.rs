use std::path::PathBuf;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::path::PathExt as _;
use ian_lint_core::file_tree::FileTree;
use ian_lint_core::lint::rule::Rule;

use crate::cross::ajax_pair::has_source;
use crate::cross::ajax_pair::is_source;

pub const RULE: Rule = Rule {
    id: "ajax-tree",
    reason: Some("The ajax tree matches the router tree, so the path of a call gives its handler."),
};

pub fn diagnose(files: &FileTree, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let folders = |parts: &str| -> Vec<PathBuf> {
        let mut folders: Vec<PathBuf> = srcs.iter().map(|src| src.join(parts)).filter(|folder| has_source(files, folder)).collect();
        folders.sort();
        folders
    };
    let routers = folders("router/api");
    let mut diagnostics = Vec::new();
    // A project with no API router does not have this structure.
    let Some(first) = routers.first() else { return diagnostics };
    for api in folders("util/ajax/api") {
        for file in files.files_below(&api) {
            let Ok(relative) = file.strip_prefix(&api) else { continue };
            if !is_source(file) || !file.name().is_some_and(|name| name.ends_with(".ts")) {
                continue;
            }
            // A file with a folder of the same name adjacent to it is a module file, not a handler file.
            let has_handler = relative.ancestors().any(|place| {
                routers
                    .iter()
                    .any(|router| files.has_file(&router.join(place.with_extension("rs"))) && !has_source(files, &router.join(place.with_extension(""))))
            });
            if has_handler {
                continue;
            }
            diagnostics.push(Diagnostic::ian_lint(
                file,
                1,
                1,
                RULE,
                format!("The ajax file has no handler file `{}`.", first.join(relative.with_extension("rs")).display()),
                "Give the ajax file the path of the handler file, or put it in a folder with the path of the handler file.",
            ));
        }
    }
    diagnostics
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
    fn an_ajax_tree_that_matches_the_router_tree_passes() {
        let files = tree(&[
            "web/src/util/ajax/shared-types.ts",
            "web/src/util/ajax/other/call.ts",
            "web/src/util/ajax/api/account/login.ts",
            "web/src/util/ajax/api/team/member/invite.ts",
            "api/src/router/api.rs",
            "api/src/router/api/account.rs",
            "api/src/router/api/account/login.rs",
            "api/src/router/api/account/logout.rs",
            "api/src/router/api/team/member/invite.rs",
        ]);
        assert!(diagnose(&files, &srcs()).is_empty());
    }

    #[test]
    fn an_ajax_file_in_the_folder_of_a_handler_file_passes() {
        let files = tree(&[
            "web/src/util/ajax/api/client/create.ts",
            "web/src/util/ajax/api/client/policy/list.ts",
            "api/src/router/api.rs",
            "api/src/router/api/client.rs",
        ]);
        assert!(diagnose(&files, &srcs()).is_empty());
    }

    #[test]
    fn a_project_with_no_api_router_passes() {
        let files = tree(&["web/src/util/ajax/api/account/login.ts", "api/src/lib.rs"]);
        assert!(diagnose(&files, &srcs()).is_empty());
    }

    #[test]
    fn an_ajax_file_without_a_handler_file_fails() {
        let files = tree(&[
            "web/src/util/ajax/api/account/login.ts",
            "web/src/util/ajax/api/public/account/logout.ts",
            "web/src/util/ajax/api/account.ts",
            "api/src/router/api/account.rs",
            "api/src/router/api/account/login.rs",
            "api/src/router/api/account/logout.rs",
        ]);
        let found = diagnose(&files, &srcs());
        let problems: Vec<_> = found.iter().map(|item| (item.path.to_str(), item.problem.as_str())).collect();
        assert_eq!(
            problems,
            [
                (Some("web/src/util/ajax/api/account.ts"), "The ajax file has no handler file `api/src/router/api/account.rs`."),
                (
                    Some("web/src/util/ajax/api/public/account/logout.ts"),
                    "The ajax file has no handler file `api/src/router/api/public/account/logout.rs`."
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
        let files = tree(&["src/util/ajax/api/account.ts", "src/util/ajax/api/team.ts", "../backend/src/router/api/account.rs"]);
        let found = diagnose(&files, &[PathBuf::from("src"), PathBuf::from("../backend/src")]);
        let problems: Vec<_> = found.iter().map(|item| (item.path.to_str(), item.problem.as_str())).collect();
        assert_eq!(
            problems,
            [(Some("src/util/ajax/api/team.ts"), "The ajax file has no handler file `../backend/src/router/api/team.rs`.")]
        );
    }

    #[test]
    fn a_file_that_no_rule_reads_is_not_checked() {
        let mut files = tree(&["web/src/util/ajax/api/client/create.ts", "web/src/util/ajax/api/global.d.ts", "api/src/router/api/client.rs"]);
        files.files.insert(Path::new("api/src/router/api/client/README.md").to_path_buf(), File::Other.into());
        assert!(diagnose(&files, &srcs()).is_empty());

        let mut no_router = tree(&["web/src/util/ajax/api/account/login.ts", "api/src/lib.rs"]);
        no_router.files.insert(Path::new("api/src/router/api/README.md").to_path_buf(), File::Other.into());
        assert!(diagnose(&no_router, &srcs()).is_empty());
    }
}
