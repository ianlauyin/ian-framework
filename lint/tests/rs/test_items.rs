use ian_lint::file::rs::RsFile;
use syn::Item;

fn kept(source: &str) -> Vec<String> {
    let mut file = RsFile::parse(source).expect("the source is parsed");
    file.remove_test_items();
    file.ast.items.iter().flat_map(names).collect()
}

fn names(item: &Item) -> Vec<String> {
    if let Item::Fn(item) = item {
        return vec![item.sig.ident.to_string()];
    }
    let Item::Mod(item) = item else {
        return vec!["other".to_owned()];
    };
    let mut all = vec![item.ident.to_string()];
    all.extend(item.content.iter().flat_map(|(_, nested)| nested).flat_map(names));
    all
}

#[test]
fn an_item_that_does_not_name_a_test_stays() {
    let source = "\
#[cfg(feature = \"test\")]
fn a_feature() {}

#[cfg(not(test))]
fn not_in_a_test() {}

#[cfg(all(unix, not(test)))]
fn not_in_a_test_on_unix() {}

#[derive(Debug)]
struct Name;
";
    assert_eq!(kept(source), ["a_feature", "not_in_a_test", "not_in_a_test_on_unix", "other"]);
}

#[test]
fn a_test_item_is_removed() {
    let source = "\
fn run() {}

#[test]
fn reads() {}

#[tokio::test(flavor = \"multi_thread\")]
async fn waits() {}

#[cfg(test)]
fn hidden() {}

#[cfg(test)]
use std::fs;

#[cfg(test)]
mod tests {}

mod inner {
    fn stays() {}

    #[test]
    fn goes() {}
}
";
    assert_eq!(kept(source), ["run", "inner", "stays"]);
}

#[test]
fn a_cfg_that_contains_test_and_a_test_macro_are_removed() {
    let source = "\
#[cfg(all(test, unix))]
mod extra {}

#[cfg(any(test, feature = \"x\"))]
fn helper() {}

#[rstest::rstest]
fn cases() {}

#[rstest]
fn more_cases() {}

#[test_case(1)]
fn one_case(value: u32) {}
";
    assert!(kept(source).is_empty());
}
