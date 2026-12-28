use ian_lint::rule::rs_structure::router_folder::diagnose;

use crate::support::tree;

#[test]
fn a_router_with_one_file_for_each_feature_passes() {
    let files = tree(&[
        "src/router.rs",
        "src/router/feature.rs",
        "src/router/api.rs",
        "src/router/api/account.rs",
        "src/router/api/client_group.rs",
    ]);
    assert!(diagnose(&files).is_empty());
}

#[test]
fn a_folder_outside_the_api_router_passes() {
    let files = tree(&["src/router/sse/events.rs", "src/ops/router/api/account/password.rs", "tests/router/api/account/login.rs"]);
    assert!(diagnose(&files).is_empty());
}

#[test]
fn a_folder_in_the_api_router_fails_one_time() {
    let files = tree(&[
        "src/router/api/account.rs",
        "src/router/api/account/login.rs",
        "src/router/api/account/logout.rs",
        "src/router/api/public/team/invite.rs",
    ]);
    let found = diagnose(&files);
    let problems: Vec<_> = found.iter().map(|item| (item.path.to_str(), item.problem.as_str())).collect();
    assert_eq!(
        problems,
        [
            (Some("src/router/api/account"), "The API router has the folder `account`."),
            (Some("src/router/api/public"), "The API router has the folder `public`."),
        ]
    );
    assert_eq!(found[0].rule.id, "router-folder");
    assert_eq!(
        found[0].fix.as_deref().unwrap_or_default(),
        "Put the routes, the handlers, and the JSON types of each feature in one file directly in `src/router/api`."
    );
}

#[test]
fn a_folder_with_no_rust_file_passes() {
    let files = tree(&["src/router/api/account/login.ts", "src/router/api/account.rs"]);
    assert!(diagnose(&files).is_empty());
}
