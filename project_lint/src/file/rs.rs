pub mod comment;
pub(crate) mod macro_body;
pub(crate) mod type_name;

use proc_macro2::{Span, TokenStream, TokenTree};
use syn::{Attribute, Item, Meta};

use crate::file::rs::comment::Comment;

pub struct ParsedRustFile {
    pub ast: syn::File,
    /// All comments of the file, also the comments in a test item.
    pub comments: Vec<Comment>,
    /// The inline test modules at the top level that `remove_test_items` removed.
    pub test_modules: Vec<TestModule>,
}

pub struct TestModule {
    pub name: String,
    pub line: u32,
    pub column: u32,
    /// The module is the last item of the file.
    pub is_last: bool,
}

impl ParsedRustFile {
    /// The error starts with the line and the column.
    pub fn parse(source: &str) -> Result<Self, String> {
        let ast = syn::parse_file(source).map_err(|error| {
            let (line, column) = position(error.span());
            format!("{line}:{column}: The file does not parse: {error}")
        })?;
        Ok(Self {
            ast,
            comments: comment::comments(source),
            test_modules: Vec::new(),
        })
    }

    /// A rule does not check a test in a source file. A test item has a `cfg` that names `test` or a test attribute.
    pub fn remove_test_items(&mut self) {
        let last = self.ast.items.len().saturating_sub(1);
        for (index, item) in self.ast.items.iter().enumerate() {
            if let Item::Mod(module) = item
                && module.content.is_some()
                && module.attrs.iter().any(is_test_attr)
            {
                let (line, column) = position(module.ident.span());
                self.test_modules.push(TestModule {
                    name: module.ident.to_string(),
                    line,
                    column,
                    is_last: index == last,
                });
            }
        }
        remove_tests(&mut self.ast.items);
    }
}

const TEST_ATTRS: &[&str] = &["test", "rstest", "test_case"];

fn remove_tests(items: &mut Vec<Item>) {
    items.retain(|item| !item_attrs(item).iter().any(is_test_attr));
    for item in items {
        if let Item::Mod(module) = item
            && let Some((_, nested)) = &mut module.content
        {
            remove_tests(nested);
        }
    }
}

fn is_test_attr(attr: &Attribute) -> bool {
    if attr.path().is_ident("cfg") {
        return matches!(&attr.meta, Meta::List(list) if names_test(list.tokens.clone()));
    }
    attr.path().segments.last().is_some_and(|segment| TEST_ATTRS.iter().any(|name| segment.ident == name))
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

/// The line and the column of the start of `span`, from 1. The column counts characters.
pub fn position(span: Span) -> (u32, u32) {
    let start = span.start();
    (start.line as u32, start.column as u32 + 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use syn::Item;

    fn kept(source: &str) -> Vec<String> {
        let mut file = ParsedRustFile::parse(source).expect("the source is parsed");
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
}
