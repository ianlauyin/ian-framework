use ian_lint::rule::rs_structure::json_camel_case::diagnose;

use crate::support::tree_of;

const PATH: &str = "src/router/api/account/login.rs";

const HANDLER: &str = "\
use crate::view::client_view::ClientView;
use crate::model::{client::ClientForm, Other};
use other_crate::Outside;

async fn list() -> Result<Json<Vec<ClientView>>, Exception> {}
async fn create(Json(form): Json<ClientForm>, Json(outside): Json<Outside>) -> Json<ClientView> {}
";

fn problems(files: &[(&str, &str)]) -> Vec<(String, u32, String)> {
    let found = diagnose(&tree_of(files));
    found.into_iter().map(|item| (item.path.display().to_string(), item.line, item.problem)).collect()
}

#[test]
fn an_imported_type_with_camel_case_passes() {
    let files = [
        ("src/router/api/client.rs", HANDLER),
        (
            "src/view/client_view.rs",
            "#[derive(Serialize)]\n#[serde(rename_all = \"camelCase\")]\npub(crate) struct ClientView {}\n",
        ),
        ("src/model/client/mod.rs", "#[serde(rename_all = \"camelCase\")]\npub(crate) struct ClientForm {}\n"),
    ];
    assert!(problems(&files).is_empty());
}

#[test]
fn an_imported_type_with_no_camel_case_fails_one_time() {
    let files = [
        ("src/router/api/client.rs", HANDLER),
        ("src/view/client_view.rs", "#[derive(Serialize)]\npub(crate) struct ClientView {}\n"),
        (
            "src/model/client.rs",
            "// ian-lint-ignore --rule json-camel-case: the keys are codes\npub(crate) struct ClientForm {}\n",
        ),
        ("src/util/list.rs", "use crate::view::client_view::ClientView;\nasync fn list() -> Json<ClientView> {}\n"),
    ];
    assert_eq!(
        problems(&files),
        [(
            "src/view/client_view.rs".to_owned(),
            2,
            "The type `ClientView` in the `Json` response of the handler is not camelCase.".to_owned()
        )]
    );
}

#[test]
fn camel_case_json_types_pass() {
    let source = "\
#[derive(Deserialize)]
#[serde(rename_all = \"camelCase\")]
struct LoginRequest {}

#[derive(Serialize)]
#[serde(rename_all(serialize = \"camelCase\"))]
struct LoginResponse {}

#[derive(Serialize)]
#[serde(deny_unknown_fields, rename_all = \"camelCase\")]
struct Item {}

async fn login(Json(request): Json<LoginRequest>) -> Result<Json<Vec<Item>>, Exception> {}

async fn other() -> Json<LoginResponse> {}

async fn external(Json(value): Json<serde_json::Value>) {}
";
    assert!(diagnose(&tree_of(&[(PATH, source)])).is_empty());
}

#[test]
fn a_json_type_without_camel_case_fails() {
    let source = "\
#[derive(Deserialize)]
struct LoginRequest {}

#[derive(Serialize)]
#[serde(rename_all = \"snake_case\")]
struct Item {}

async fn login(Json(request): Json<LoginRequest>) -> Result<Json<Vec<Item>>, Exception> {}
";
    let found = diagnose(&tree_of(&[(PATH, source)]));
    assert_eq!(found.len(), 2);
    assert_eq!(found[0].rule.id, "json-camel-case");
    assert_eq!(found[0].line, 2);
    assert_eq!(found[0].problem, "The type `LoginRequest` in the `Json` request of the handler is not camelCase.");
    assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Add `#[serde(rename_all = \"camelCase\")]` to the type.");
    assert_eq!(found[1].line, 6);
    assert_eq!(found[1].problem, "The type `Item` in the `Json` response of the handler is not camelCase.");
}

#[test]
fn a_json_type_in_a_tuple_is_checked() {
    let source = "struct Item {}\nasync fn create() -> (StatusCode, Json<Item>) {}\n";
    assert_eq!(problems(&[(PATH, source)]).len(), 1);
}

#[test]
fn only_the_direction_of_the_use_is_checked() {
    let source = "\
#[serde(rename_all(serialize = \"camelCase\"))]
struct Body {}

async fn login(Json(request): Json<Body>) {}
";
    assert_eq!(diagnose(&tree_of(&[(PATH, source)])).len(), 1);
}

#[test]
fn only_a_router_file_in_src_is_checked() {
    let source = "struct Body {}\n\nasync fn find(Json(body): Json<Body>) {}\n";
    for (path, count) in [
        ("src/router.rs", 1),
        ("src/ops/router.rs", 1),
        ("src/ops/router/account.rs", 1),
        ("src/db/account.rs", 0),
        ("tests/router/account.rs", 0),
    ] {
        assert_eq!(diagnose(&tree_of(&[(path, source)])).len(), count, "{path}");
    }
}

#[test]
fn a_type_that_two_handler_files_use_fails_one_time() {
    let files = [
        ("src/router/first.rs", "struct Body {}\nasync fn first(Json(body): Json<Body>) {}\n"),
        ("src/router/second.rs", "use crate::router::first::Body;\nasync fn second(Json(body): Json<Body>) {}\n"),
    ];
    assert_eq!(problems(&files).len(), 1);
}

#[test]
fn an_ignore_comment_in_the_handler_file_stops_the_rule() {
    let source = "\
// ian-lint-ignore --rule json-camel-case: the keys are codes
struct Body {}

async fn login(Json(body): Json<Body>) {}
";
    assert!(problems(&[(PATH, source)]).is_empty());
}

#[test]
fn a_type_in_a_field_is_checked() {
    let files = [
        ("src/router/order.rs", "use crate::view::order::Order;\nasync fn list() -> Json<Order> {}\n"),
        (
            "src/view/order.rs",
            "\
use crate::view::item::Item;

#[serde(rename_all = \"camelCase\")]
pub(crate) struct Order {
    line_items: Option<Vec<Item>>,
    parent: Option<Box<Order>>,
}
",
        ),
        ("src/view/item.rs", "pub(crate) struct Item {\n    unit_price: Price,\n}\n\nstruct Price {\n    in_cents: u32,\n}\n"),
    ];
    let found: Vec<_> = problems(&files).into_iter().map(|(path, line, _)| (path, line)).collect();
    assert_eq!(found, [("src/view/item.rs".to_owned(), 1), ("src/view/item.rs".to_owned(), 5)]);
}

#[test]
fn a_type_in_an_enum_variant_is_checked() {
    let source = "\
#[serde(rename_all = \"camelCase\")]
enum Event {
    Paid(Payment),
}
struct Payment {}
async fn find() -> Json<Event> {}
";
    let found: Vec<_> = problems(&[(PATH, source)]).into_iter().map(|(_, line, _)| line).collect();
    assert_eq!(found, [5]);
}

#[test]
fn a_type_with_no_keys_passes_but_its_fields_are_checked() {
    let source = "\
#[serde(rename_all = \"camelCase\")]
struct Body {
    status: Status,
    ids: Ids,
}
enum Status {
    Active,
}
struct Ids(Vec<Id>);
struct Id {}
async fn find() -> Json<Body> {}
";
    let found: Vec<_> = problems(&[(PATH, source)]).into_iter().map(|(_, line, _)| line).collect();
    assert_eq!(found, [10]);
}
