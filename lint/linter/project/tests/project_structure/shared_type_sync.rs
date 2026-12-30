use ian_lint::rule::project_structure::shared_type_sync::diagnose;

use crate::support::check_sides;
use crate::support::tree_of;

fn paths_and_problems(files: &[(&str, &str)]) -> Vec<(String, String)> {
    let found = check_sides(diagnose, &tree_of(files));
    found.into_iter().map(|item| (item.path.display().to_string(), item.problem)).collect()
}

/// The problems of the pair `plan.ts` and `plan.rs`. `plan.rs` can import types from `status.rs` and from a model.
fn problems(rs: &str, ts: &str) -> Vec<String> {
    let files = [
        ("src/util/ajax/shared-type/plan.ts", ts),
        ("backend/src/shared_type/plan.rs", rs),
        ("src/util/ajax/shared-type/team/status.ts", "export enum Status { Active = \"Active\" }"),
        ("backend/src/shared_type/team/status.rs", "#[derive(Serialize)] pub enum Status { Active }"),
        ("backend/src/model/fund.rs", "#[derive(Serialize)] pub struct Fund { id: i32 }"),
    ];
    paths_and_problems(&files).into_iter().map(|(_, problem)| problem).collect()
}

const PLAN: &str = "\
use crate::shared_type::team::status::Status;
#[derive(Serialize)]
#[serde(rename_all = \"camelCase\")]
pub struct Plan {
    plan_id: Uuid,
    status: Option<Status>,
    rates: Vec<Option<f64>>,
    texts: Vec<Text>,
    #[serde(rename = \"x\")]
    other: HashMap<String, u8>,
}
#[derive(Deserialize)] pub struct Text { en: String }
pub enum NotJson { A }
";
const IMPORT: &str = "import type {Status} from \"util/ajax/shared-type/team/status\";";
const FIELDS: &str = "planId: string; status: Status | null; rates: (number | null)[]; texts: Text[]; x: Record<string, number>;";

/// The frontend file of `PLAN` with these fields of `Plan`.
fn plan_ts(import: &str, fields: &str) -> String {
    format!("{import}\nexport interface Plan {{ {fields} }}\nexport interface Text {{ en: string; }}")
}

#[test]
fn two_folders_with_the_same_files_pass() {
    let files = [
        ("src/util/ajax/shared-type/client-view.ts", "export interface ClientView { id: string; }"),
        ("src/util/ajax/shared-type/team/member.ts", ""),
        ("src/util/ajax/shared-type/global.d.ts", ""),
        ("backend/src/shared_type.rs", "mod client_view; mod team;"),
        ("backend/src/shared_type/client_view.rs", "#[derive(Serialize)] struct ClientView { id: Uuid }"),
        ("backend/src/shared_type/team.rs", "mod member;"),
        ("backend/src/shared_type/team/member.rs", ""),
    ];
    assert_eq!(paths_and_problems(&files), []);
    assert_eq!(paths_and_problems(&[("src/index.tsx", ""), ("backend/src/lib.rs", "")]), []);
}

#[test]
fn a_file_with_no_pair_fails() {
    let files = [
        ("src/util/ajax/shared-type/policy.ts", ""),
        ("backend/src/shared_type/team.rs", "mod my_plan;\n#[derive(Serialize)] struct Team { id: Uuid }"),
        ("backend/src/shared_type/team/my_plan.rs", "#[derive(Serialize)] struct MyPlan { id: Uuid }"),
    ];
    let expected = [
        ("src/util/ajax/shared-type/policy.ts", "The file has no backend file `src/shared_type/policy.rs`."),
        (
            "src/util/ajax/shared-type",
            "The frontend has no file `src/util/ajax/shared-type/team/my-plan.ts` for the backend file `src/shared_type/team/my_plan.rs`.",
        ),
        (
            "src/util/ajax/shared-type",
            "The frontend has no file `src/util/ajax/shared-type/team.ts` for the backend file `src/shared_type/team.rs`.",
        ),
    ];
    assert_eq!(paths_and_problems(&files), expected.map(|(path, problem)| (path.to_owned(), problem.to_owned())));
}

#[test]
fn a_type_is_compared_only_with_the_file_of_the_same_path() {
    let files = [
        ("src/util/ajax/shared-type/a.ts", "export interface Rate { value: number; }"),
        ("backend/src/shared_type/a.rs", ""),
        ("backend/src/model/rate.rs", "#[derive(Serialize)] struct Rate { value: u8 }"),
    ];
    let problem = "The backend file `src/shared_type/a.rs` has no type of this kind with the name `Rate`.";
    assert_eq!(paths_and_problems(&files), [("src/util/ajax/shared-type/a.ts".to_owned(), problem.to_owned())]);
}

#[test]
fn a_type_with_the_same_fields_passes() {
    for path in ["util/ajax/shared-type/team/status", "./team/status", "./team/status.ts"] {
        let import = format!("import type {{Status}} from \"{path}\";");
        assert_eq!(problems(PLAN, &plan_ts(&import, FIELDS)), [""; 0], "{path}");
    }
}

#[test]
fn a_field_that_does_not_agree_fails() {
    let fields = "name: string; status: Status; rates: number[]; texts?: Text[]; x: string;";
    let problem = |field: &str, actual: &str, expected: &str| format!("The field `{field}` of `Plan` has the type `{actual}`, but the backend file `src/shared_type/plan.rs` gives `{expected}`.");
    assert_eq!(
        problems(PLAN, &plan_ts(IMPORT, fields)),
        [
            "The type `Plan` does not have `planId` of the backend file `src/shared_type/plan.rs`.".to_owned(),
            problem("status", "Status", "Status | null"),
            problem("rates", "number[]", "(number | null)[]"),
            problem("texts", "Text[] | undefined", "Text[]"),
            "`name` of the type `Plan` is not in the backend file `src/shared_type/plan.rs`.".to_owned(),
        ]
    );
}

#[test]
fn a_type_that_is_not_imported_from_its_shared_type_file_fails() {
    for import in ["", "import type {Status} from \"util/ajax/shared-type/status\";"] {
        assert_eq!(
            problems(PLAN, &plan_ts(import, FIELDS)),
            ["The type `Status` of the field `status` is not imported from `util/ajax/shared-type/team/status`."],
            "{import}"
        );
    }
}

#[test]
fn a_backend_type_that_is_not_in_the_shared_type_folder_fails() {
    let rs = "use crate::model::fund::Fund;\n#[derive(Serialize)] pub struct Plan { fund: Fund }";
    assert_eq!(
        problems(rs, "export interface Plan { fund: Fund; }"),
        ["The backend type `Fund` of the field `fund` is not in `src/shared_type`."]
    );
}

#[test]
fn a_type_that_is_only_on_one_side_fails() {
    let rs = "#[derive(Serialize)] struct A { id: u8 }\n#[derive(Deserialize)] enum B { C }\n#[derive(Serialize)] enum D { E(u8) }\nenum NotJson { F }";
    let no_type = |name: &str| format!("The file has no type `{name}` of the backend file `src/shared_type/plan.rs`.");
    assert_eq!(problems(rs, ""), ["A", "B", "D"].map(no_type));
    let no_backend_type = |name: &str| format!("The backend file `src/shared_type/plan.rs` has no type of this kind with the name `{name}`.");
    let ts = "export interface A { id: number; }\nexport enum B { C = \"C\" }\nexport type D = {E: number};";
    let extra = "\nexport interface G {}\nexport enum H { I = \"i\" }\nexport type J = string;";
    assert_eq!(problems(rs, ts), [""; 0]);
    assert_eq!(problems(rs, &format!("{ts}{extra}")), ["G", "H", "J"].map(no_backend_type));
}

#[test]
fn a_type_of_a_different_kind_fails() {
    let rs = "#[derive(Serialize)] struct A { id: u8 }\n#[derive(Serialize)] enum B { C }\n#[derive(Serialize)] enum D { E(u8) }";
    let no_backend_type = |name: &str| format!("The backend file `src/shared_type/plan.rs` has no type of this kind with the name `{name}`.");
    assert_eq!(
        problems(rs, "export type A = {id: number};\nexport type B = \"C\";\nexport enum D { E = \"E\" }"),
        ["A", "B", "D"].map(no_backend_type)
    );
}

#[test]
fn an_enum_value_that_is_only_on_one_side_fails() {
    let rs = "#[derive(Serialize)] #[serde(rename_all = \"snake_case\")] pub enum Kind { Active, PaidUp, #[serde(rename = \"y\")] C }";
    assert_eq!(problems(rs, "export enum Kind { Active = \"active\", PaidUp = \"paid_up\", C = \"y\" }"), [""; 0]);
    assert_eq!(
        problems(rs, "export enum Kind { Active = \"active\", PaidUp = \"paidUp\", C = \"y\" }"),
        [
            "The type `Kind` does not have `paid_up` of the backend file `src/shared_type/plan.rs`.",
            "`paidUp` of the type `Kind` is not in the backend file `src/shared_type/plan.rs`.",
        ]
    );
}

#[test]
fn a_generic_type_fails() {
    let rs = "#[derive(Serialize)] pub struct Page<T> { items: Vec<T> }\n#[derive(Serialize)] pub struct Plan { page: Page<String> }";
    let ts = "export interface Page<T> { items: T[]; }\nexport interface Plan { page: Page<string>; }";
    assert_eq!(problems(rs, ts), ["The backend type `Page` of the field `page` is generic."]);
}

/// The enum with the tag is in a different file than its struct.
#[test]
fn a_struct_in_an_enum_with_a_tag_has_the_tag_field() {
    let check = |attributes: &str, field: &str| {
        let ts = format!("export interface Life {{ {field} cover: number; }}");
        let plan = format!("use crate::shared_type::life::Life;\n#[derive(Serialize)] #[serde({attributes})] pub enum Plan {{ Life(Box<Life>), Other {{ id: u8 }}, None }}");
        let files = [
            ("src/util/ajax/shared-type/life.ts", ts.as_str()),
            ("src/util/ajax/shared-type/plan.ts", "export type Plan = Life;"),
            ("backend/src/shared_type/life.rs", "#[derive(Serialize)] pub struct Life { cover: f64 }"),
            ("backend/src/shared_type/plan.rs", plan.as_str()),
        ];
        paths_and_problems(&files).into_iter().map(|(_, problem)| problem).collect::<Vec<_>>()
    };
    let tag = "tag = \"kind\"";
    assert_eq!(check(tag, "kind: PlanKind.Life;"), [""; 0]);
    assert_eq!(check(tag, ""), ["The type `Life` does not have `kind` of the backend file `src/shared_type/life.rs`."]);
    for (field, actual) in [
        ("kind: PlanKind.Other;", "PlanKind.Other"),
        ("kind: OtherKind.Life;", "OtherKind.Life"),
        ("kind?: PlanKind.Life;", "PlanKind.Life | undefined"),
    ] {
        assert_eq!(
            check(tag, field),
            [format!(
                "The field `kind` of `Life` has the type `{actual}`, but the backend file `src/shared_type/life.rs` gives `PlanKind.Life`."
            )]
        );
    }
    for attributes in ["tag = \"kind\", content = \"data\"", "rename_all = \"camelCase\""] {
        assert_eq!(check(attributes, ""), [""; 0], "{attributes}");
        assert_eq!(
            check(attributes, "kind: PlanKind.Life;"),
            ["`kind` of the type `Life` is not in the backend file `src/shared_type/life.rs`."]
        );
    }
}

#[test]
fn an_enum_with_the_values_of_a_tag_has_the_name_of_the_backend_enum_and_the_tag() {
    let rs = "#[derive(Serialize)] #[serde(tag = \"type\", rename_all = \"camelCase\")] pub enum Term { Years { years: u8 }, WholeLife }";
    let term = "export type Term = {type: TermType};";
    assert_eq!(problems(rs, &format!("{term}\nexport enum TermType {{ Years = \"years\", WholeLife = \"wholeLife\" }}")), [""; 0]);
    assert_eq!(
        problems(rs, &format!("{term}\nexport enum TermType {{ Years = \"years\", Old = \"old\" }}")),
        [
            "The type `TermType` does not have `wholeLife` of the backend file `src/shared_type/plan.rs`.",
            "`old` of the type `TermType` is not in the backend file `src/shared_type/plan.rs`.",
        ]
    );
    assert_eq!(
        problems(rs, &format!("{term}\nexport enum TermKind {{ Years = \"years\" }}")),
        ["The backend file `src/shared_type/plan.rs` has no type of this kind with the name `TermKind`."]
    );
}
