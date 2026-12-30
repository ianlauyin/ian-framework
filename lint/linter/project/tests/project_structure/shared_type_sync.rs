use ian_lint::rule::project_structure::shared_type_sync::diagnose;

use crate::support::check_sides;
use crate::support::tree_of;

fn problems(shared_ts: &str, backend: &[(&str, &str)]) -> Vec<String> {
    let mut files = vec![("src/util/ajax/shared-type.ts", shared_ts)];
    files.extend(backend);
    check_sides(diagnose, &tree_of(&files)).into_iter().map(|item| item.problem).collect()
}

const CLIENT: &str = "\
#[derive(Serialize)] #[serde(rename_all = \"camelCase\")] pub struct Client { group_id: Uuid, title: Title }
#[derive(Serialize)] #[serde(rename_all = \"lowercase\")] pub enum Title { Mr, Dr }
";

#[test]
fn types_with_the_same_fields_and_values_pass() {
    let shared_ts = "export interface Client { groupId: string; title: Title; }\nexport enum Title { Mr = \"mr\", Dr = \"dr\" }\nexport type Other = Client | null;";
    assert_eq!(problems(shared_ts, &[("backend/src/model/client.rs", CLIENT)]), [""; 0]);
}

#[test]
fn a_field_and_a_value_that_are_only_on_one_side_fail() {
    let shared_ts = "export interface Client { group: string; title: Title; }\nexport enum Title { Mr = \"mr\", Ms = \"ms\" }";
    assert_eq!(
        problems(shared_ts, &[("backend/src/model/client.rs", CLIENT)]),
        [
            "The type `Client` does not have `groupId` of the backend file `src/model/client.rs`.",
            "`group` of the type `Client` is not in the backend file `src/model/client.rs`.",
            "The type `Title` does not have `dr` of the backend file `src/model/client.rs`.",
            "`ms` of the type `Title` is not in the backend file `src/model/client.rs`.",
        ]
    );
}

#[test]
fn a_type_with_no_backend_type_of_its_kind_fails() {
    let shared_ts = "export interface Title { mr: string; }\nexport enum Client { A = \"a\" }";
    assert_eq!(
        problems(shared_ts, &[("backend/src/model/client.rs", CLIENT), ("backend/tests/a.rs", "struct Title { mr: u8 }")]),
        ["The backend has no struct `Title`.", "The backend has no enum `Client`."]
    );
}

#[test]
fn a_struct_in_an_enum_with_a_tag_has_the_field_of_the_tag() {
    let plan = "#[derive(Serialize)] #[serde(tag = \"kind\")] pub enum Plan { Life(Life), Term { years: u8 } }";
    let backend = [
        ("backend/src/model/plan.rs", plan),
        ("backend/src/model/plan/life.rs", "#[derive(Serialize)] pub struct Life { cover: f64 }"),
    ];
    assert_eq!(problems("export interface Life { kind: Kind.Life; cover: number; }", &backend), [""; 0]);
    assert_eq!(
        problems("export interface Life { cover: number; }", &backend),
        ["The type `Life` does not have `kind` of the backend file `src/model/plan/life.rs`."]
    );
}

#[test]
fn a_name_in_two_backend_files_fails() {
    let backend = [
        ("backend/src/a.rs", "struct Rate { value: u8 }"),
        ("backend/src/b.rs", "struct Rate { value: u8 }"),
        ("backend/src/c.rs", "enum Rate { A }"),
    ];
    assert_eq!(
        problems("interface Rate { value: number; }", &backend),
        ["The backend files `src/a.rs` and `src/b.rs` have a type with the name `Rate`."]
    );
}

#[test]
fn a_frontend_with_no_shared_type_file_is_not_checked() {
    assert!(check_sides(diagnose, &tree_of(&[("backend/src/model/client.rs", CLIENT)])).is_empty());
}

#[test]
fn a_name_is_the_name_that_serde_writes() {
    let model = "\
#[derive(Serialize)] #[serde(rename_all = \"camelCase\")] pub struct A { r#type: u8, #[serde(rename = \"x\")] b_c: u8 }
#[derive(Serialize)] #[serde(rename_all = \"snake_case\")] pub enum B { PaidUp, #[serde(rename = \"y\")] C }
";
    let shared_ts = "interface A { type: number; x: number; }\nenum B { PaidUp = \"paid_up\", C = \"y\" }";
    assert_eq!(problems(shared_ts, &[("backend/src/model/a.rs", model)]), [""; 0]);
}

#[test]
fn a_simple_type_in_the_shared_type_file_is_compared() {
    let shared_ts = "export interface Client { groupId: string | null; title: Title; }\nexport type Title = string;";
    assert_eq!(
        problems(shared_ts, &[("backend/src/model/client.rs", CLIENT)]),
        ["The field `groupId` of `Client` has the type `string | null`, but the backend file `src/model/client.rs` gives `string`."]
    );
}

#[test]
fn a_custom_type_that_the_shared_type_file_does_not_declare_fails() {
    let plan = "use crate::model::client::Title;\n#[derive(Serialize)] pub struct Plan { titles: Vec<Title>, extra: HashMap<String, u8> }";
    let backend = [("backend/src/model/client.rs", CLIENT), ("backend/src/model/plan.rs", plan)];
    let interface = "export interface Plan { titles: Title[]; extra: Extra; }";
    for import in ["", "import type {Title} from \"util/title\";"] {
        assert_eq!(
            problems(&format!("{import}\n{interface}"), &backend),
            ["The type `Title` of the field `titles` is not declared in this file."],
            "{import}"
        );
    }
    assert_eq!(problems(&format!("{interface}\nexport enum Title {{ Mr = \"mr\", Dr = \"dr\" }}"), &backend), [""; 0]);
}

#[test]
fn a_view_file_is_not_checked() {
    let files = [("src/util/ajax/view/a-view.ts", "export interface AView { id: string; }"), ("backend/src/lib.rs", "")];
    assert!(check_sides(diagnose, &tree_of(&files)).is_empty());
}

#[test]
fn an_enum_with_the_values_of_a_tag_has_the_name_of_the_backend_enum_and_the_tag() {
    let model = "#[derive(Serialize)] #[serde(tag = \"type\", rename_all = \"camelCase\")] pub enum Term { Years { years: u8 }, WholeLife }";
    let backend = [("backend/src/model/term.rs", model)];
    assert_eq!(problems("export enum TermType { Years = \"years\", WholeLife = \"wholeLife\" }", &backend), [""; 0]);
    assert_eq!(
        problems("export enum TermType { Years = \"years\", Old = \"old\" }", &backend),
        [
            "The type `TermType` does not have `wholeLife` of the backend file `src/model/term.rs`.",
            "`old` of the type `TermType` is not in the backend file `src/model/term.rs`.",
        ]
    );
    for name in ["Term", "TermKind", "TermCategory"] {
        assert_eq!(
            problems(&format!("export enum {name} {{ Years = \"years\" }}"), &backend),
            [format!("The backend has no enum `{name}`.")]
        );
    }
}
