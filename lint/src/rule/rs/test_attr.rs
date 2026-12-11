// A test is outside the `tests` folder.
// Move the test under the `tests` folder.
// Why a lint rule: Tests live in the `tests` folder. `mod tests` in `lib.rs` or `main.rs` stays.

use std::path::{Path, PathBuf};

use proc_macro2::{TokenStream, TokenTree};
use syn::spanned::Spanned as _;
use syn::{Attribute, ImplItem, Item, Meta, TraitItem};

use crate::diagnostic::Diagnostic;
use crate::file::place::Place;
use crate::file::rs::{RsFile, position};
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "test-attr",
    reason: Some("Tests live in the `tests` folder. `mod tests` in `lib.rs` or `main.rs` stays."),
};

const TEST_ATTRS: &[&str] = &["test", "rstest", "test_case"];

pub fn diagnose(path: &Path, file: &RsFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let place = Place::new(path, srcs);
    if place.in_folder("tests") {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    report_attrs(&file.ast.attrs, false, path, &mut diagnostics);
    walk(&file.ast.items, &place, path, &mut diagnostics);
    diagnostics
}

fn walk(items: &[Item], place: &Place, path: &Path, diagnostics: &mut Vec<Diagnostic>) {
    for item in items {
        let keep_cfg_test = is_crate_root(place) && is_mod_test(item);
        report_attrs(item_attrs(item), keep_cfg_test, path, diagnostics);
        if let Item::Mod(module) = item {
            if let Some((_, nested)) = &module.content {
                walk(nested, place, path, diagnostics);
            }
        } else if let Item::Impl(block) = item {
            for impl_item in &block.items {
                report_attrs(impl_attrs(impl_item), false, path, diagnostics);
            }
        } else if let Item::Trait(block) = item {
            for trait_item in &block.items {
                report_attrs(trait_attrs(trait_item), false, path, diagnostics);
            }
        }
    }
}

fn report_attrs(attrs: &[Attribute], keep_cfg_test: bool, path: &Path, diagnostics: &mut Vec<Diagnostic>) {
    for attr in attrs {
        if keep_cfg_test && is_cfg_test(attr) {
            continue;
        }
        if is_test_attr(attr) {
            let (line, column) = position(attr.span());
            diagnostics.push(Diagnostic::ian_lint(
                path,
                line,
                column,
                RULE,
                "A test is outside the `tests` folder.",
                "Move the test under the `tests` folder.",
            ));
        }
    }
}

fn is_crate_root(place: &Place) -> bool {
    place.is_file("lib.rs") || place.is_file("main.rs")
}

fn is_mod_test(item: &Item) -> bool {
    matches!(item, Item::Mod(module) if module.ident == "tests")
}

fn is_test_attr(attr: &Attribute) -> bool {
    is_cfg_test(attr) || attr.path().segments.last().is_some_and(|segment| TEST_ATTRS.iter().any(|name| segment.ident == name))
}

fn is_cfg_test(attr: &Attribute) -> bool {
    if !attr.path().is_ident("cfg") {
        return false;
    }
    if let Meta::List(list) = &attr.meta { names_test(list.tokens.clone()) } else { false }
}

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

fn impl_attrs(item: &ImplItem) -> &[Attribute] {
    match item {
        ImplItem::Const(item) => &item.attrs,
        ImplItem::Fn(item) => &item.attrs,
        ImplItem::Type(item) => &item.attrs,
        ImplItem::Macro(item) => &item.attrs,
        ImplItem::Verbatim(_) | _ => &[],
    }
}

fn trait_attrs(item: &TraitItem) -> &[Attribute] {
    match item {
        TraitItem::Const(item) => &item.attrs,
        TraitItem::Fn(item) => &item.attrs,
        TraitItem::Type(item) => &item.attrs,
        TraitItem::Macro(item) => &item.attrs,
        TraitItem::Verbatim(_) | _ => &[],
    }
}
