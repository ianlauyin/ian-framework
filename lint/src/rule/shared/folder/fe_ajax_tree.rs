// The ajax file has no handler file `{path}`.
// Give the ajax file the path of the handler file, or put it in a folder with the path of the handler file.
// Why a lint rule: The ajax tree matches the router tree, so the path of a call gives its handler.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::place::{file_name, in_src, without_dot};
use crate::file_tree::FileTree;
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "ajax-tree",
    reason: Some("The ajax tree matches the router tree, so the path of a call gives its handler."),
};

pub fn diagnose(files: &FileTree, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let folders = files.dirs().into_iter().filter(|path| in_src(path, srcs));
    folders.flat_map(|path| diagnose_folder(path, files, srcs)).collect()
}

fn diagnose_folder(path: &Path, files: &FileTree, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let folder = without_dot(path);
    if !srcs.iter().any(|src| without_dot(src).join("util").join("ajax").join("api") == folder) {
        return Vec::new();
    }
    let routers: Vec<_> = files
        .dirs()
        .into_iter()
        .filter(|dir| {
            let dir = without_dot(dir);
            srcs.iter().any(|src| without_dot(src).join("router").join("api") == dir)
        })
        .collect();
    let Some(first) = routers.first() else {
        return Vec::new();
    };
    let mut diagnostics = Vec::new();
    for (file, _) in files.files() {
        let Ok(relative) = file.strip_prefix(path) else {
            continue;
        };
        if !file_name(file).ends_with(".ts") {
            continue;
        }
        let handler = relative.with_extension("rs");
        if relative.ancestors().any(|place| {
            routers
                .iter()
                .any(|router| files.has_file(&router.join(place.with_extension("rs"))) && !files.has_dir(&router.join(place.with_extension(""))))
        }) {
            continue;
        }
        diagnostics.push(Diagnostic::ian_lint(
            file,
            1,
            1,
            RULE,
            format!("The ajax file has no handler file `{}`.", first.join(&handler).display()),
            "Give the ajax file the path of the handler file, or put it in a folder with the path of the handler file.",
        ));
    }
    diagnostics
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rule::shared::folder::tests::tree;
    use std::path::PathBuf;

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
}
