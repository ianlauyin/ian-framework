use std::path::PathBuf;

use ian_lint::file_tree::FileTree;
use ian_lint::rule::folder::rs_router_folder::diagnose;

fn tree(paths: &[&str]) -> FileTree {
    FileTree {
        root: PathBuf::new(),
        files: paths.iter().map(PathBuf::from).collect(),
    }
}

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
    let files = tree(&[
        "api/src/public/page.rs",
        "api/src/ops/router/api/public/password.rs",
        "api/src/ops/router/api/password.rs",
    ]);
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
    let files = tree(&[
        "api/src/router/api/public/account/login.rs",
        "api/src/router/api/account/protected/logout.rs",
    ]);
    let found = diagnose(&files, &srcs());
    let problems: Vec<_> = found
        .iter()
        .map(|item| (item.path.to_str(), item.problem.as_str()))
        .collect();
    assert_eq!(
        problems,
        [
            (
                Some("api/src/router/api/account/protected"),
                "The folder `protected` is an access tier."
            ),
            (
                Some("api/src/router/api/public"),
                "The folder `public` is an access tier."
            ),
        ]
    );
    assert_eq!(found[0].rule.id, "router-folder");
    assert_eq!(
        found[0].fix,
        "Give the folder the name of its feature, and put the access tier in the module file of the feature."
    );
}
