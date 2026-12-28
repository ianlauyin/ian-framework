use std::path::Path;

use ian_lint::rule::project_structure::view_sync::diagnose;
use ian_lint_core::file::File;

use crate::support::check_sides;
use crate::support::tree_of;

fn paths_and_problems(files: &[(&str, &str)]) -> Vec<(String, String)> {
    let found = check_sides(diagnose, &tree_of(files));
    found.into_iter().map(|item| (item.path.display().to_string(), item.problem)).collect()
}

#[test]
fn two_view_folders_with_the_same_files_pass() {
    let files = [
        ("src/util/ajax/view/client-view.ts", ""),
        ("src/util/ajax/view/team/member-view.ts", ""),
        ("src/util/ajax/view/global.d.ts", ""),
        ("backend/src/view.rs", ""),
        ("backend/src/view/client_view.rs", ""),
        ("backend/src/view/team.rs", ""),
        ("backend/src/view/team/member_view.rs", ""),
    ];
    assert_eq!(paths_and_problems(&files), []);
}

#[test]
fn a_backend_with_no_views_is_not_checked() {
    assert_eq!(paths_and_problems(&[("src/util/ajax/view/client-view.ts", ""), ("backend/src/lib.rs", "")]), []);
}

#[test]
fn a_frontend_with_no_view_folder_has_an_error_for_each_backend_view() {
    assert_eq!(
        paths_and_problems(&[("src/index.tsx", ""), ("backend/src/view/client_view.rs", "")]),
        [(
            "src/util/ajax/view".to_owned(),
            "The frontend has no file `src/util/ajax/view/client-view.ts` for the backend view `src/view/client_view.rs`.".to_owned()
        )]
    );
}

#[test]
fn a_view_with_no_pair_fails_and_a_view_with_a_wrong_name_is_the_pair_of_its_view() {
    let mut files = tree_of(&[
        ("src/util/ajax/view/client_view.ts", ""),
        ("src/util/ajax/view/planView.ts", ""),
        ("src/util/ajax/view/policy-view.ts", ""),
        ("backend/src/view/client_view.rs", ""),
        ("backend/src/view/plan_view.rs", ""),
        ("backend/src/view/account_view.rs", ""),
    ]);
    files.files.insert(Path::new("backend/src/view/account_view/README.md").to_path_buf(), File::Other.into());
    let found = check_sides(diagnose, &files);
    let found: Vec<_> = found.iter().map(|item| (item.path.to_str().unwrap_or_default(), item.problem.as_str())).collect();
    assert_eq!(
        found,
        [
            ("src/util/ajax/view/policy-view.ts", "The view file has no backend view `src/view/policy_view.rs`."),
            (
                "src/util/ajax/view",
                "The frontend has no file `src/util/ajax/view/account-view.ts` for the backend view `src/view/account_view.rs`."
            ),
        ]
    );
}

/// The problems of the view `src/view/plan_view.rs`. It can import types from `src/model/plan.rs`.
fn plan_problems(view: &str, view_ts: &str) -> Vec<String> {
    let model = "#[derive(Serialize)] pub enum Status { Active }";
    let files = [
        ("src/util/ajax/view/plan-view.ts", view_ts),
        ("backend/src/view/plan_view.rs", view),
        ("backend/src/model/plan.rs", model),
        ("backend/src/view/fund_view.rs", "#[derive(Serialize)] pub struct FundView { id: i32 }"),
        ("src/util/ajax/view/fund-view.ts", "export interface FundView { id: number; }"),
    ];
    paths_and_problems(&files).into_iter().map(|(_, problem)| problem).collect()
}

const VIEW: &str = "\
use crate::model::plan::Status;
use crate::view::fund_view::FundView;
#[derive(Serialize)]
#[serde(rename_all = \"camelCase\")]
pub struct PlanView {
    plan_id: Uuid,
    status: Option<Status>,
    risk: Option<i16>,
    rates: Vec<Option<f64>>,
    r#type: FundView,
    texts: Vec<Text>,
    #[serde(rename = \"x\")]
    other: HashMap<String, u8>,
}
#[derive(Serialize)] pub struct Text { en: String }
pub enum NotJson { A }
";
const IMPORT: &str = "import type {Status} from \"util/ajax/shared-type\";";
const FIELDS: &str = "planId: string; status: Status | null; risk: number | null; rates: (number | null)[]; type: FundView; texts: Text[]; x: Record<string, number>;";

/// The view file of `VIEW` with these fields of `PlanView`.
fn view_ts(import: &str, fields: &str) -> String {
    format!("{import}\nexport interface PlanView {{ {fields} }}\nexport interface Text {{ en: string; }}")
}

#[test]
fn a_view_with_the_same_fields_passes() {
    for path in ["util/ajax/shared-type", "../shared-type", "../shared-type.ts"] {
        let import = format!("import type {{Status}} from \"{path}\";");
        assert_eq!(plan_problems(VIEW, &view_ts(&import, FIELDS)), [""; 0], "{path}");
    }
}

#[test]
fn a_field_that_is_only_on_one_side_fails() {
    let fields = FIELDS.replace("planId", "name");
    assert_eq!(
        plan_problems(VIEW, &view_ts(IMPORT, &fields)),
        [
            "The type `PlanView` does not have `planId` of the backend file `src/view/plan_view.rs`.",
            "`name` of the type `PlanView` is not in the backend file `src/view/plan_view.rs`.",
        ]
    );
}

#[test]
fn a_field_with_a_different_type_fails() {
    let fields = "planId?: string; status: Status; risk: number; rates: number[]; type: string; texts: Text; x: string;";
    let problem = |field: &str, actual: &str, expected: &str| format!("The field `{field}` of `PlanView` has the type `{actual}`, but the backend file `src/view/plan_view.rs` gives `{expected}`.");
    assert_eq!(
        plan_problems(VIEW, &view_ts(IMPORT, fields)),
        [
            problem("planId", "string | undefined", "string"),
            problem("risk", "number", "number | null"),
            problem("rates", "number[]", "(number | null)[]"),
            problem("type", "string", "FundView"),
            problem("texts", "Text", "Text[]"),
        ]
    );
}

#[test]
fn a_shared_type_that_is_not_imported_from_the_shared_type_file_fails() {
    for import in ["", "import type {Status} from \"util/status\";", "enum Status { Active = \"Active\" }"] {
        assert_eq!(
            plan_problems(VIEW, &view_ts(import, FIELDS)),
            ["The type `Status` of the field `status` is not imported from `util/ajax/shared-type`."],
            "{import}"
        );
    }
}

#[test]
fn a_struct_and_an_enum_with_no_pair_fail() {
    let view = "#[derive(Serialize)] pub struct PlanView { id: u8 }\n#[derive(Serialize)] pub enum Kind { A }";
    assert_eq!(
        plan_problems(view, ""),
        [
            "The file has no interface `PlanView` for the struct in the backend file `src/view/plan_view.rs`.",
            "The file has no enum `Kind` for the enum in the backend file `src/view/plan_view.rs`.",
        ]
    );
}

#[test]
fn a_type_with_json_that_the_rule_cannot_compare_passes() {
    let view = "#[derive(Serialize)] pub struct Id(u8);\n#[derive(Serialize)] pub enum Plan { Life(u8) }";
    assert_eq!(plan_problems(view, ""), [""; 0]);
}

#[test]
fn a_struct_in_an_enum_with_a_tag_has_the_field_of_the_tag() {
    let view = "#[derive(Serialize)] #[serde(tag = \"kind\")] pub enum Plan { Life(Life) }\n#[derive(Serialize)] pub struct Life { cover: f64 }";
    assert_eq!(plan_problems(view, "export interface Life { kind: \"Life\"; cover: number; }"), [""; 0]);
    assert_eq!(
        plan_problems(view, "export interface Life { cover: number; }"),
        ["The type `Life` does not have `kind` of the backend file `src/view/plan_view.rs`."]
    );
}

#[test]
fn an_enum_value_that_is_only_on_one_side_fails() {
    let view = "#[derive(Serialize)] #[serde(rename_all = \"snake_case\")] pub enum Kind { Active, PaidUp }";
    assert_eq!(plan_problems(view, "export enum Kind { Active = \"active\", PaidUp = \"paid_up\" }"), [""; 0]);
    assert_eq!(
        plan_problems(view, "export enum Kind { Active = \"active\", PaidUp = \"paidUp\" }"),
        [
            "The type `Kind` does not have `paid_up` of the backend file `src/view/plan_view.rs`.",
            "`paidUp` of the type `Kind` is not in the backend file `src/view/plan_view.rs`.",
        ]
    );
}
