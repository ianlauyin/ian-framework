use std::path::PathBuf;

use ian_lint_core::file::File;
use ian_lint_core::file::rs::RsFile;
use ian_lint_core::file_tree::FileTree;
use ian_lint_shared_rule::rs_structure::plain_serde_type::diagnose;

fn problems(files: &[(&str, &str)]) -> Vec<(u32, u32, String)> {
    let files = files.iter().map(|(path, source)| {
        let rs = RsFile::parse(source).unwrap();
        let source = (*source).to_owned();
        (PathBuf::from(path), File::Rs { source, rs }.into())
    });
    let found = diagnose(&FileTree { files: files.collect() });
    found.into_iter().map(|item| (item.line, item.column, item.problem)).collect()
}

#[test]
fn a_struct_with_named_fields_and_an_enum_pass() {
    let source = "\
#[derive(Serialize)]
pub struct Client { id: Uuid, title: Option<Title> }
#[derive(serde::Deserialize)]
pub enum Title { Mr, Other(String) }
";
    assert_eq!(problems(&[("src/a.rs", source)]), []);
}

#[test]
fn a_type_alias_in_a_field_of_a_serde_type_fails() {
    let alias = "pub type Name = String;\npub type Stream = Vec<u8>;";
    let source = "\
#[derive(Serialize)]
struct Client {
    names: Vec<Name>,
}
#[derive(Deserialize)]
enum Event {
    Paid(Name),
}
struct NoJson { name: Name }
fn read() -> Stream {}
";
    let problem = "The type of the field has the type alias `Name`.";
    assert_eq!(problems(&[("src/a.rs", source), ("src/b.rs", alias)]), [(3, 16, problem.to_owned()), (7, 10, problem.to_owned())]);
}

#[test]
fn an_impl_of_a_serde_trait_fails() {
    let source = "\
struct A { b: u8 }
impl Serialize for A {}
impl<'de> serde::Deserialize<'de> for A {}
impl Display for A {}
impl A {}
";
    assert_eq!(
        problems(&[("src/a.rs", source)]),
        [(2, 1, "The code has an impl of `Serialize`.".to_owned()), (3, 1, "The code has an impl of `Deserialize`.".to_owned())]
    );
}

#[test]
fn a_struct_with_no_named_fields_fails_only_with_serde() {
    let source = "#[derive(Serialize)]\npub struct Id(Uuid);\n#[derive(Deserialize)]\nstruct Empty;\nstruct Limit(usize);";
    assert_eq!(
        problems(&[("src/a.rs", source)]),
        [
            (2, 12, "The struct `Id` has serde, but it has no named fields.".to_owned()),
            (4, 8, "The struct `Empty` has serde, but it has no named fields.".to_owned()),
        ]
    );
}

#[test]
fn a_file_outside_src_is_not_checked() {
    assert_eq!(problems(&[("tests/a.rs", "impl Serialize for A {}")]), []);
}
