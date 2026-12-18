// The folder `{name}` is an access tier.
// Give the folder the name of its feature, and put the access tier in the module file of the feature.
// Why a lint rule: Each feature of the API is one folder or one file, so a new access tier or a new permission does not move a file.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::place::{file_name, in_src, strip_current_dir_components};
use crate::file_tree::SourceFileIndex;
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "api-router-feature-layout",
    reason: Some("Each feature of the API is one folder or one file, so a new access tier or a new permission does not move a file."),
};

const TIERS: [&str; 2] = ["public", "protected"];

pub fn diagnose(files: &SourceFileIndex, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let folders = files.dirs().into_iter().filter(|path| in_src(path, srcs));
    folders.flat_map(|path| diagnose_folder(path, srcs)).collect()
}

fn diagnose_folder(path: &Path, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let folder = strip_current_dir_components(path);
    let name = file_name(path);
    if !TIERS.contains(&name)
        || !srcs.iter().any(|src| {
            let api = strip_current_dir_components(src).join("router").join("api");
            folder != api && folder.starts_with(api)
        })
    {
        return Vec::new();
    }
    vec![Diagnostic::ian_project_lint(
        path,
        1,
        1,
        RULE,
        format!("The folder `{name}` is an access tier."),
        "Give the folder the name of its feature, and put the access tier in the module file of the feature.",
    )]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rule::cross_file::tests::tree;
    use std::path::PathBuf;

    fn srcs() -> Vec<PathBuf> {
        vec![PathBuf::from("api/src")]
    }

    #[test]
    fn a_router_with_feature_folders_passes() {
        let files = tree(&[
            "api/src/router.rs",
            "api/src/router/routes.rs",
            "api/src/router/api.rs",
            "api/src/router/api/account.rs",
            "api/src/router/api/account/login.rs",
            "api/src/router/api/team/member/invite.rs",
        ]);
        assert!(diagnose(&files, &srcs()).is_empty());
    }

    #[test]
    fn a_folder_outside_the_api_router_passes() {
        let files = tree(&["api/src/public/page.rs", "api/src/ops/router/api/public/password.rs", "api/src/ops/router/api/password.rs"]);
        assert!(diagnose(&files, &srcs()).is_empty());
    }

    #[test]
    fn a_feature_file_directly_in_the_api_router_passes() {
        let files = tree(&[
            "api/src/router/api.rs",
            "api/src/router/api/account.rs",
            "api/src/router/api/client.rs",
            "api/src/router/api/account/logout.rs",
        ]);
        assert!(diagnose(&files, &srcs()).is_empty());
    }

    #[test]
    fn an_access_tier_folder_fails() {
        let files = tree(&["api/src/router/api/public/account/login.rs", "api/src/router/api/account/protected/logout.rs"]);
        let found = diagnose(&files, &srcs());
        let problems: Vec<_> = found.iter().map(|item| (item.path.to_str(), item.problem.as_str())).collect();
        assert_eq!(
            problems,
            [
                (Some("api/src/router/api/account/protected"), "The folder `protected` is an access tier."),
                (Some("api/src/router/api/public"), "The folder `public` is an access tier."),
            ]
        );
        assert_eq!(found[0].rule.id, "api-router-feature-layout");
        assert_eq!(
            found[0].fix.as_deref().unwrap_or_default(),
            "Give the folder the name of its feature, and put the access tier in the module file of the feature."
        );
    }
}
