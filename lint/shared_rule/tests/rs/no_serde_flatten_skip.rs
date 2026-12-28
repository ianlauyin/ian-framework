use std::path::Path;

use ian_lint_core::file::rs::RsFile;
use ian_lint_shared_rule::rs::no_serde_flatten_skip::diagnose;

#[test]
fn a_flatten_field_fails() {
    let source = "\
struct A {
    #[serde(flatten)]
    b: B,
    #[serde(default, flatten)]
    c: C,
}
enum D {
    E {
        #[serde(flatten)]
        f: F,
    },
}
";
    let found = diagnose(Path::new("src/a.rs"), &RsFile::parse(source).unwrap());
    assert_eq!(found.iter().map(|item| (item.line, item.column)).collect::<Vec<_>>(), [(2, 13), (4, 22), (9, 17)]);
}

#[test]
fn a_different_flatten_passes() {
    let source = "\
struct A {
    #[serde(default, rename = \"flatten\")]
    b: B,
    #[clap(flatten)]
    c: C,
}
fn d() { e.iter().flatten(); }
";
    assert!(diagnose(Path::new("src/a.rs"), &RsFile::parse(source).unwrap()).is_empty());
}

#[test]
fn each_skip_attribute_fails() {
    let source = "\
struct A {
    #[serde(skip)]
    b: B,
    #[serde(default, skip_serializing)]
    c: C,
    #[serde(skip_deserializing)]
    d: D,
    #[serde(skip_serializing_if = \"Option::is_none\")]
    e: Option<E>,
}
enum F {
    #[serde(skip)]
    G,
}
";
    let found = diagnose(Path::new("src/a.rs"), &RsFile::parse(source).unwrap());
    assert_eq!(found.iter().map(|item| (item.line, item.column)).collect::<Vec<_>>(), [(2, 13), (4, 22), (6, 13), (8, 13), (12, 13)]);
    assert_eq!(found[3].problem, "The code has the serde attribute `skip_serializing_if`.");
}

#[test]
fn a_different_skip_passes() {
    let source = "struct A {\n#[serde(rename = \"skip\")]\nb: B,\n#[sqlx(skip)]\nc: C,\n}";
    assert!(diagnose(Path::new("src/a.rs"), &RsFile::parse(source).unwrap()).is_empty());
}
