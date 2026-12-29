use crate::support::check;

use ian_lint::rule::rs::router_function_first::diagnose;

const PATH: &str = "src/router/api/client.rs";

#[test]
fn a_router_function_before_the_handlers_passes() {
    let source = "\
use axum::Router;

struct ClientView;

pub(super) fn client() -> Router {
    Router::new()
}

async fn list() {}

fn sort() {}

#[cfg(test)]
mod tests {
    fn helper() {}
}
";
    assert!(check(PATH, diagnose, source).is_empty());
}

#[test]
fn a_file_with_no_function_passes() {
    assert!(check(PATH, diagnose, "struct ClientView;\nimpl ClientView { fn new() -> Self { Self } }\n").is_empty());
}

#[test]
fn a_first_function_that_is_not_the_router_function_fails() {
    let fix = "Put the `pub(super)` function that makes the router before each other function of the file.";
    let sources = [
        ("async fn list() {}\n\npub(super) fn client() {}\n", "list"),
        ("fn sort() {}\n\npub(super) fn client() {}\n", "sort"),
        ("pub(crate) fn client() {}\n", "client"),
        ("pub fn client() {}\n", "client"),
        ("pub(in super) fn client() {}\n", "client"),
        ("pub(super) async fn list() {}\n\npub(super) fn client() {}\n", "list"),
    ];
    for (source, name) in sources {
        let problem = format!("The first function of the route file is `{name}`, and it is not the `pub(super)` router function.");
        assert_eq!(check(PATH, diagnose, source), [format!("1 {problem} | {fix}")], "{source}");
    }
}

#[test]
fn a_file_that_is_not_directly_in_the_api_router_passes() {
    let source = "async fn list() {}\n\npub(super) fn client() {}\n";
    for path in [
        "src/router/api.rs",
        "src/router/feature.rs",
        "src/router/api/client/list.rs",
        "src/ops/router/api/client.rs",
        "src/view/client.rs",
    ] {
        assert!(check(path, diagnose, source).is_empty(), "{path}");
    }
}

#[test]
fn an_ignore_comment_stops_the_rule() {
    let source = "// ian-lint-ignore --rule router-function-first: the handler is first\nasync fn list() {}\n";
    assert!(check(PATH, diagnose, source).is_empty());
}
