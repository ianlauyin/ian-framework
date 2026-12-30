use ian_lint::rule::project_structure::ajax_backend_sync::diagnose;
use ian_lint_core::diagnostic::Diagnostic;

use crate::support::check_sides;
use crate::support::tree_of;

const ROUTE_FILE: &str = "\
struct ClientFormRequest {}
#[derive(Deserialize)] #[serde(rename_all = \"lowercase\")] enum ClientKind { One }
fn client() -> Router {
    Router::new()
        .route(\"/clients\", get(list).post(create))
        .route(\"/clients/{id}\", routing::put(update))
        .route(\"/clients/{id}/logo\", post(logo_upload))
}
fn helper() {}
async fn list() {}
async fn create() {}
async fn update() {}
async fn logo_upload() {}
";
const LIST: &str = "export function clientListAjax() {}\n";

fn diagnostics(path: &str, service: &str) -> Vec<Diagnostic> {
    check_sides(diagnose, &tree_of(&[(path, service), ("backend/src/router/api/client.rs", ROUTE_FILE)]))
}

/// The errors of `client.ts`. An exported function is added after `service`, because each service file has one.
fn problems(service: &str) -> Vec<(u32, u32, String)> {
    let found = diagnostics("src/util/ajax/api/client.ts", &format!("{service}{LIST}"));
    found.into_iter().map(|item| (item.line, item.column, item.problem)).collect()
}

fn paths_and_problems(files: &[(&str, &str)]) -> Vec<(String, String)> {
    let found = check_sides(diagnose, &tree_of(files));
    found.into_iter().map(|item| (item.path.display().to_string(), item.problem)).collect()
}

#[test]
fn a_service_file_with_all_the_handlers_of_its_route_file_passes() {
    let service = "\
export interface ClientFormRequest {}
export enum ClientKind { One = \"one\" }
type Local = string;
export function clientCreateAjax(request) {
    return ajax(\"/clients\", \"POST\", request);
}
export function clientUpdateAjax(id, request) {
    return ajax(\"/clients/{id}\", \"PUT\", request, {id});
}
export function clientLogoUploadAjax(file) {
    other(\"/no-route\");
    return upload(\"/api/clients/{id}/logo\", \"file\", file);
}
function local() {}
";
    assert_eq!(problems(service), []);
}

#[test]
fn a_service_file_has_the_path_of_its_route_file() {
    let files = [
        ("src/util/ajax/api/client-group.ts", "export function clientGroupJoinAjax() {}"),
        ("src/util/ajax/api/client/list.ts", LIST),
        ("src/util/ajax/api/team/log-out.ts", "export function teamLogOutAjax() {}"),
        ("src/util/ajax/api/global.d.ts", ""),
        ("backend/src/router/api/client.rs", ROUTE_FILE),
        ("backend/src/router/api/client_group.rs", "async fn join() {}"),
        ("backend/src/router/api/team/log_out.rs", "async fn log_out() {}"),
    ];
    assert_eq!(
        paths_and_problems(&files),
        [(
            "src/util/ajax/api/client/list.ts".to_owned(),
            "The ajax file has no backend route file `src/router/api/client/list.rs`.".to_owned()
        )]
    );
}

#[test]
fn a_service_file_with_no_route_file_has_only_the_error_to_remove_it() {
    let files = tree_of(&[
        ("src/util/ajax/api/client.ts", "export type Id = string;\nexport function listAjax() { ajax(\"/none\", \"GET\"); }"),
        ("backend/src/lib.rs", ""),
    ]);
    let found = check_sides(diagnose, &files);
    let problems: Vec<_> = found.iter().map(|item| item.problem.as_str()).collect();
    assert_eq!(problems, ["The ajax file has no backend route file `src/router/api/client.rs`."]);
    assert!(found[0].fix.as_deref().unwrap().starts_with("Remove the file."));
}

#[test]
fn each_file_below_ajax_has_a_kebab_case_name() {
    let files = [
        ("src/util/ajax/shared-type.ts", ""),
        ("src/util/ajax/shared_type.ts", ""),
        ("src/util/ajax/view/client-view.ts", ""),
        ("src/util/ajax/view/clientView.ts", ""),
        ("src/util/ajax/api/client_group.ts", "export function clientGroupJoinAjax() {}"),
        ("src/util/other_file.ts", ""),
        ("backend/src/router/api/client_group.rs", "async fn join() {}"),
    ];
    assert_eq!(
        paths_and_problems(&files),
        [
            ("src/util/ajax/api/client_group.ts", "The file name `client_group` is not `kebab-case`."),
            ("src/util/ajax/shared_type.ts", "The file name `shared_type` is not `kebab-case`."),
            ("src/util/ajax/view/clientView.ts", "The file name `clientView` is not `kebab-case`."),
        ]
        .map(|(path, problem)| (path.to_owned(), problem.to_owned()))
    );
    let found = diagnostics("src/util/ajax/shared_type.ts", "");
    assert_eq!(found[0].rule.id, "ajax-backend-sync");
    assert_eq!(found[0].fix.as_deref(), Some("Rename the file to `shared-type`, and update the imports."));
}

#[test]
fn a_function_with_a_different_name_or_with_no_handler_fails() {
    let service = "\
export function listAjax() {}
export function clientsListAjax() {}
export function clientList() {}
export function clientDeleteAjax() {}
  export function clientHelperAjax() {}
";
    let name_problem = |name: &str| format!("The function `{name}` does not have a name that starts with `client` and ends with `Ajax`.");
    let handler_problem = |name: &str, handler: &str| format!("The function `{name}` has no handler `{handler}` in the backend file `src/router/api/client.rs`.");
    assert_eq!(
        problems(service),
        [
            (1, 8, name_problem("listAjax")),
            (2, 8, name_problem("clientsListAjax")),
            (3, 8, name_problem("clientList")),
            (4, 8, handler_problem("clientDeleteAjax", "delete")),
            (5, 10, handler_problem("clientHelperAjax", "helper")),
        ]
    );
}

#[test]
fn a_service_file_with_no_exported_function_fails() {
    let found = diagnostics("src/util/ajax/api/client.ts", "function clientListAjax() {}");
    let found: Vec<_> = found.iter().map(|item| item.problem.as_str()).collect();
    assert_eq!(found, ["The file has no exported function with a name that starts with `client` and ends with `Ajax`."]);
}

#[test]
fn a_call_with_a_different_path_or_method_fails() {
    let service = "\
ajax(\"/client\", \"GET\");
ajax(\"/clients\", \"DELETE\");
ajax(path, \"GET\");
  ajax(`/clients/${path}`, \"GET\");
upload(\"/clients/{id}/logo\", \"file\", file);
upload(\"/api/clients/{id}\", \"file\", file);
";
    assert_eq!(
        problems(service),
        [
            (1, 1, "The path `/client` is not a route in the backend file `src/router/api/client.rs`."),
            (2, 1, "The route `/clients` in the backend file `src/router/api/client.rs` has no `DELETE` handler."),
            (3, 1, "The path of `ajax` is not a string literal."),
            (4, 3, "The path of `ajax` is not a string literal."),
            (6, 1, "The route `/clients/{id}` in the backend file `src/router/api/client.rs` has no `POST` handler."),
        ]
        .map(|(line, column, problem)| (line, column, problem.to_owned()))
    );
}

#[test]
fn a_type_that_the_route_file_does_not_have_fails() {
    let service = "interface ClientRequest {}\nexport enum Kind { One = \"one\" }\n";
    assert_eq!(
        problems(service),
        [(1, 1, "ClientRequest"), (2, 8, "Kind")].map(|(line, column, name)| (line, column, format!("The type `{name}` is not a struct or an enum in the backend file `src/router/api/client.rs`.")))
    );
}

#[test]
fn an_exported_type_alias_fails() {
    let service = "type Local = string;\nexport type ClientFormRequest = Local;\nexport type Id = string;\n";
    assert_eq!(
        problems(service),
        [(2, "ClientFormRequest"), (3, "Id")].map(|(line, name)| (line, 8, format!("The exported type `{name}` is a type alias.")))
    );
}

/// The problems of the types in `plan.ts`. Its route file imports a type from `model` and a type from `view`.
fn type_problems(types: &str) -> Vec<String> {
    let route_file = "\
use crate::model::status::Status;
use crate::view::fund_view::FundView;
#[derive(Deserialize)] #[serde(rename_all = \"camelCase\")] struct PlanRequest { plan_name: Option<String>, status: Status, part: Part }
#[derive(Deserialize)] struct Part { id: Uuid }
#[derive(Serialize)] struct PlanResponse { funds: Vec<FundView> }
#[derive(Deserialize)] #[serde(rename_all = \"lowercase\")] enum Kind { One, Two }
async fn list() {}
";
    let service = format!("{types}\nexport function planListAjax() {{}}");
    let files = [
        ("src/util/ajax/api/plan.ts", service.as_str()),
        ("backend/src/router/api/plan.rs", route_file),
        ("backend/src/model/status.rs", "#[derive(Deserialize)] pub enum Status { Active }"),
        ("backend/src/view/fund_view.rs", "#[derive(Serialize)] pub struct FundView { id: i32 }"),
    ];
    paths_and_problems(&files).into_iter().map(|(_, problem)| problem).collect()
}

#[test]
fn a_type_that_agrees_with_the_route_file_passes() {
    for path in ["util/ajax/shared-type", "../shared-type", "../shared-type.ts"] {
        let types = format!(
            "import type {{Status}} from \"{path}\";
export interface PlanRequest {{ planName: string | null; status: Status; part: Part; }}
export interface Part {{ id: string; }}
export interface PlanResponse {{ funds: FundView[]; }}
export enum Kind {{ One = \"one\", Two = \"two\" }}"
        );
        assert_eq!(type_problems(&types), [""; 0], "{path}");
    }
}

#[test]
fn a_type_that_does_not_agree_with_the_route_file_fails() {
    let types = "\
export interface PlanRequest { planName: string; status: Status; part: string; old: string; }
export interface PlanResponse {}
export enum Kind { One = \"one\", Three = \"three\" }";
    assert_eq!(
        type_problems(types),
        [
            "The field `planName` of `PlanRequest` has the type `string`, but the backend file `src/router/api/plan.rs` gives `string | null`.",
            "The type `Status` of the field `status` is not imported from `util/ajax/shared-type`.",
            "The field `part` of `PlanRequest` has the type `string`, but the backend file `src/router/api/plan.rs` gives `Part`.",
            "`old` of the type `PlanRequest` is not in the backend file `src/router/api/plan.rs`.",
            "The type `PlanResponse` does not have `funds` of the backend file `src/router/api/plan.rs`.",
            "The type `Kind` does not have `two` of the backend file `src/router/api/plan.rs`.",
            "`three` of the type `Kind` is not in the backend file `src/router/api/plan.rs`.",
        ]
    );
}
