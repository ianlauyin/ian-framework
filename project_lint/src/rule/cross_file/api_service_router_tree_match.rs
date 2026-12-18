// The ajax file has no handler file `{path}`.
// Give the ajax file the path of the handler file, or put it in a folder with the path of the handler file.
// Why a lint rule: The ajax tree matches the router tree, so the path of a call gives its handler.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::place::{file_name, in_src, strip_current_dir_components};
use crate::file_tree::SourceFileIndex;
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "api-service-router-tree-match",
    reason: Some("The ajax tree matches the router tree, so the path of a call gives its handler."),
};

pub fn diagnose(files: &SourceFileIndex, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let folders = files.dirs().into_iter().filter(|path| in_src(path, srcs));
    folders.flat_map(|path| diagnose_folder(path, files, srcs)).collect()
}

fn diagnose_folder(path: &Path, files: &SourceFileIndex, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let folder = strip_current_dir_components(path);
    if !srcs.iter().any(|src| strip_current_dir_components(src).join("api").join("services") == folder) {
        return Vec::new();
    }
    let routers: Vec<_> = files
        .dirs()
        .into_iter()
        .filter(|dir| {
            let dir = strip_current_dir_components(dir);
            srcs.iter().any(|src| strip_current_dir_components(src).join("router").join("api") == dir)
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
                .any(|router| files.has_file(&router.join(place.with_extension("rs"))) && !files.has_indexed_files_below(&router.join(place.with_extension(""))))
        }) {
            continue;
        }
        diagnostics.push(Diagnostic::ian_project_lint(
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
    use crate::rule::cross_file::tests::tree;
    use std::path::PathBuf;

    fn srcs() -> Vec<PathBuf> {
        vec![PathBuf::from("web/src"), PathBuf::from("api/src")]
    }

    #[test]
    fn an_ajax_tree_that_matches_the_router_tree_passes() {
        let files = tree(&[
            "web/src/util/ajax/shared-types.ts",
            "web/src/util/ajax/other/call.ts",
            "web/src/api/services/account/login.ts",
            "web/src/api/services/team/member/invite.ts",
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
            "web/src/api/services/client/create.ts",
            "web/src/api/services/client/policy/list.ts",
            "api/src/router/api.rs",
            "api/src/router/api/client.rs",
        ]);
        assert!(diagnose(&files, &srcs()).is_empty());
    }

    #[test]
    fn a_project_with_no_api_router_passes() {
        let files = tree(&["web/src/api/services/account/login.ts", "api/src/lib.rs"]);
        assert!(diagnose(&files, &srcs()).is_empty());
    }

    #[test]
    fn an_ajax_file_without_a_handler_file_fails() {
        let files = tree(&[
            "web/src/api/services/account/login.ts",
            "web/src/api/services/public/account/logout.ts",
            "web/src/api/services/account.ts",
            "api/src/router/api/account.rs",
            "api/src/router/api/account/login.rs",
            "api/src/router/api/account/logout.rs",
        ]);
        let found = diagnose(&files, &srcs());
        let problems: Vec<_> = found.iter().map(|item| (item.path.to_str(), item.problem.as_str())).collect();
        assert_eq!(
            problems,
            [
                (Some("web/src/api/services/account.ts"), "The ajax file has no handler file `api/src/router/api/account.rs`."),
                (
                    Some("web/src/api/services/public/account/logout.ts"),
                    "The ajax file has no handler file `api/src/router/api/public/account/logout.rs`."
                ),
            ]
        );
        assert_eq!(found[0].rule.id, "api-service-router-tree-match");
        assert_eq!(
            found[0].fix.as_deref().unwrap_or_default(),
            "Give the ajax file the path of the handler file, or put it in a folder with the path of the handler file."
        );
    }
}
