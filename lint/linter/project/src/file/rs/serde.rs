//! The `serde` attributes.

use std::collections::BTreeMap;

use syn::Attribute;
use syn::Expr;
use syn::ExprLit;
use syn::Fields;
use syn::Ident;
use syn::Lit;
use syn::Meta;
use syn::MetaNameValue;
use syn::Token;
use syn::punctuated::Punctuated;

use ian_lint_core::file::rs::derive::derives;
use ian_lint_core::file::rs::node::Node;
use ian_lint_core::file_tree::FileTree;

use crate::file::rs::RsFileExt;
use crate::file::rs::TypeItem;

/// serde can give a name for only one direction: `rename(serialize = "a")`.
#[derive(Clone, Copy)]
pub(crate) enum Direction {
    Serialize,
    Deserialize,
}

impl Direction {
    /// The direction of the names in the JSON. A type with only `Deserialize`, such as a request, has the names that serde reads.
    pub(crate) fn of_type(attrs: &[Attribute]) -> Self {
        if derives(attrs, "Serialize") { Self::Serialize } else { Self::Deserialize }
    }

    const fn name(self) -> &'static str {
        match self {
            Self::Serialize => "serialize",
            Self::Deserialize => "deserialize",
        }
    }
}

/// The parts of the `serde` attributes: `rename_all = "camelCase"` and `default` for
/// `#[serde(rename_all = "camelCase", default)]`.
pub(crate) struct SerdeAttrs(Vec<Meta>);

impl SerdeAttrs {
    pub(crate) fn new(attrs: &[Attribute]) -> Self {
        let parts = attrs
            .iter()
            .filter(|attr| attr.path().is_ident("serde"))
            .filter_map(|attr| attr.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated).ok())
            .flatten();
        Self(parts.collect())
    }

    /// `a` for `name = "a"`, and for `name(serialize = "a")` when `direction` is `Serialize`.
    pub(crate) fn text(&self, name: &str, direction: Direction) -> Option<String> {
        let part = self.0.iter().find(|part| part.path().is_ident(name))?;
        if let Meta::List(list) = part {
            let directions = list.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated).ok()?;
            directions.iter().find(|inner| inner.path().is_ident(direction.name())).and_then(text_value)
        } else {
            text_value(part)
        }
    }

    /// If the attributes have one of the parts, such as `with`.
    pub(crate) fn has(&self, names: &[&str]) -> bool {
        self.0.iter().any(|part| names.iter().any(|name| part.path().is_ident(name)))
    }
}

/// The key that serde adds to each struct in a variant of an enum with a tag: `category` for `tag = "category"`.
pub(crate) fn serde_tag_fields(files: &FileTree) -> BTreeMap<&'static Ident, String> {
    let mut serde_tag_fields = BTreeMap::new();
    let files = files.files().filter_map(|(_, file)| file.rs());
    for item in files.flat_map(RsFileExt::types) {
        let TypeItem::Enum(item) = item else { continue };
        // With `content`, the tag is adjacent to the data and not in it.
        let attrs = SerdeAttrs::new(&item.attrs);
        let Some(tag) = attrs.text("tag", Direction::Serialize).filter(|_| !attrs.has(&["content"])) else {
            continue;
        };
        let variants = item.variants.iter().filter(|variant| matches!(variant.fields, Fields::Unnamed(_)));
        for field in variants.flat_map(|variant| &variant.fields) {
            for name in Node::names_of_type(&field.ty) {
                serde_tag_fields.entry(name).or_insert_with(|| tag.clone());
            }
        }
    }
    serde_tag_fields
}

/// `a` for `name = "a"`.
fn text_value(part: &Meta) -> Option<String> {
    if let Meta::NameValue(MetaNameValue {
        value: Expr::Lit(ExprLit { lit: Lit::Str(text), .. }),
        ..
    }) = part
    {
        Some(text.value())
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use syn::ItemStruct;

    use super::Direction;
    use super::SerdeAttrs;

    fn item(attribute: &str) -> ItemStruct {
        syn::parse_str(&format!("{attribute} struct A;")).unwrap()
    }

    #[test]
    fn text_can_be_only_for_one_direction() {
        let text = |attribute: &str| {
            let attrs = SerdeAttrs::new(&item(attribute).attrs);
            [Direction::Serialize, Direction::Deserialize].map(|direction| attrs.text("rename_all", direction))
        };
        let camel = || Some("camelCase".to_owned());
        assert_eq!(text("#[serde(default, rename_all = \"camelCase\")]"), [camel(), camel()]);
        assert_eq!(text("#[serde(rename_all(serialize = \"camelCase\"))]"), [camel(), None]);
        assert_eq!(
            text("#[serde(rename_all(serialize = \"snake_case\", deserialize = \"camelCase\"))]"),
            [Some("snake_case".to_owned()), camel()]
        );
        assert_eq!(text("#[derive(Debug)]"), [None, None]);
    }

    #[test]
    fn has_finds_one_of_the_names() {
        assert!(SerdeAttrs::new(&item("#[serde(default, untagged)]").attrs).has(&["tag", "untagged"]));
        assert!(!SerdeAttrs::new(&item("#[serde(default)]").attrs).has(&["untagged"]));
    }
}
