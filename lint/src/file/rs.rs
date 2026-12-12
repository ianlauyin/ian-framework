pub(crate) mod item;
pub(crate) mod macro_body;

use proc_macro2::{Span, TokenStream, TokenTree};
use syn::{Attribute, Item, Meta};

pub struct RsFile {
    pub ast: syn::File,
}

impl RsFile {
    /// The error starts with the line and the column.
    pub fn parse(source: &str) -> Result<Self, String> {
        let ast = syn::parse_file(source).map_err(|error| {
            let (line, column) = position(error.span());
            format!("{line}:{column}: The file does not parse: {error}")
        })?;
        Ok(Self { ast })
    }

    /// A rule does not check a test in a source file. A test item has a `cfg` that names `test` or a test attribute.
    pub fn remove_test_items(&mut self) {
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
