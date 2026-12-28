use proc_macro2::TokenStream;
use proc_macro2::TokenTree;
use syn::Attribute;
use syn::Item;
use syn::Meta;

use crate::file::rs::position::SpannedExt as _;

pub struct TestModule {
    pub name: String,
    pub line: u32,
    pub column: u32,
    /// The module is the last item of the file.
    pub is_last: bool,
}

const TEST_ATTRS: &[&str] = &["test", "rstest", "test_case"];

/// Returns the inline test modules directly in `items`, not the test modules in a nested module.
pub(super) fn extract_tests(items: &mut Vec<Item>) -> Vec<TestModule> {
    let count = items.len();
    let mut index = 0;
    let mut test_modules = Vec::new();
    items.retain_mut(|item| {
        index += 1;
        let is_test = item_attrs(item).iter().any(|attr| {
            if attr.path().is_ident("cfg") {
                matches!(&attr.meta, Meta::List(list) if names_test(list.tokens.clone()))
            } else {
                attr.path().segments.last().is_some_and(|segment| TEST_ATTRS.iter().any(|name| segment.ident == name))
            }
        });
        if let Item::Mod(module) = item
            && let Some((_, nested)) = &mut module.content
        {
            if is_test {
                let (line, column) = module.ident.position();
                test_modules.push(TestModule {
                    name: module.ident.to_string(),
                    line,
                    column,
                    is_last: index == count,
                });
            } else {
                extract_tests(nested);
            }
        }
        !is_test
    });
    test_modules
}

/// A `test` in `not(...)` is not a test.
fn names_test(tokens: TokenStream) -> bool {
    let mut negated = false;
    for tree in tokens {
        match tree {
            TokenTree::Ident(ident) => {
                if ident == "test" {
                    return true;
                }
                negated = ident == "not";
            }
            TokenTree::Group(group) => {
                if !negated && names_test(group.stream()) {
                    return true;
                }
                negated = false;
            }
            TokenTree::Punct(_) | TokenTree::Literal(_) => negated = false,
        }
    }
    false
}

fn item_attrs(item: &Item) -> &[Attribute] {
    match item {
        Item::Const(item) => &item.attrs,
        Item::Enum(item) => &item.attrs,
        Item::ExternCrate(item) => &item.attrs,
        Item::Fn(item) => &item.attrs,
        Item::ForeignMod(item) => &item.attrs,
        Item::Impl(item) => &item.attrs,
        Item::Macro(item) => &item.attrs,
        Item::Mod(item) => &item.attrs,
        Item::Static(item) => &item.attrs,
        Item::Struct(item) => &item.attrs,
        Item::Trait(item) => &item.attrs,
        Item::TraitAlias(item) => &item.attrs,
        Item::Type(item) => &item.attrs,
        Item::Union(item) => &item.attrs,
        Item::Use(item) => &item.attrs,
        // A new kind of item in a later version of `syn`.
        Item::Verbatim(_) | _ => &[],
    }
}

#[cfg(test)]
mod tests {
    use syn::Item;

    use super::extract_tests;

    fn kept(source: &str) -> Vec<String> {
        let mut items = syn::parse_file(source).unwrap().items;
        extract_tests(&mut items);
        items.iter().flat_map(names).collect()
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

    #[test]
    fn an_inline_test_module_at_the_top_level_is_recorded() {
        let source = "\
#[cfg(test)]
mod declared;

#[cfg(test)]
mod early {}

#[test]
fn reads() {}

mod inner {
    #[cfg(test)]
    mod nested {}
}

#[cfg(test)]
pub mod last {}
";
        let test_modules = extract_tests(&mut syn::parse_file(source).unwrap().items);
        let modules: Vec<_> = test_modules.iter().map(|module| (module.name.as_str(), module.line, module.column, module.is_last)).collect();
        assert_eq!(modules, [("early", 5, 5, false), ("last", 16, 9, true)]);
    }
}
