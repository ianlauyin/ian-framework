use std::path::{Path, PathBuf};

use crate::source::with_source;
use ian_lint::rule::rs::model_import::check;

fn srcs() -> Vec<PathBuf> {
    vec![PathBuf::from("api/src")]
}

const SOURCE: &str = "\
use crate::model::account::Account;
use crate::model;
use crate::{service, model as m};
use {crate::model::client::Client, std::fmt::Debug};

fn run() {
    let _ = crate::model::client::list();
    assert!(crate::model::ready());
}
";

#[test]
fn a_model_path_in_a_router_file_fails() {
    for path in [
        "api/src/router.rs",
        "api/src/router/api/account/login.rs",
        "api/src/ops/router.rs",
        "api/src/ops/router/operation/account/password.rs",
    ] {
        let found = with_source(Path::new(path), SOURCE, &srcs(), check);
        let lines: Vec<_> = found.iter().map(|item| item.line).collect();
        assert_eq!(lines, [1, 2, 3, 4, 7, 8]);
        assert_eq!(found[0].rule, "model-import");
        assert_eq!(
            found[0].problem,
            "A `crate::model` path is in a router file."
        );
        assert_eq!(
            found[0].fix,
            "Move the code that uses `crate::model` to `service/`."
        );
    }
}

#[test]
fn a_model_path_outside_a_router_file_passes() {
    for path in [
        "api/src/service/account.rs",
        "api/src/model/client.rs",
        "api/src/main.rs",
        "api/src/tests/router/account.rs",
    ] {
        assert!(with_source(Path::new(path), SOURCE, &srcs(), check).is_empty());
    }
}

#[test]
fn a_path_that_is_not_the_model_module_passes() {
    let source = "\
use crate::service::model;
use crate::models::Account;

fn run() {
    let _ = model::run();
}
";
    assert!(
        with_source(
            Path::new("api/src/router/api/account.rs"),
            source,
            &srcs(),
            check
        )
        .is_empty()
    );
}
