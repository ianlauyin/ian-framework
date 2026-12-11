// The inherent impl of `{name}` comes after a trait impl.
// Put the inherent impl before the trait impls.
// Why a lint rule: The methods of a public type come before the trait impls.

use std::path::{Path, PathBuf};

use std::collections::BTreeSet;

use syn::spanned::Spanned as _;
use syn::{Item, Visibility};

use crate::diagnostic::Diagnostic;
use crate::file::rs::item::type_name;
use crate::file::rs::{RsFile, position};
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "impl-order",
    reason: Some("The methods of a public type come before the trait impls."),
};

pub fn diagnose(path: &Path, file: &RsFile, _srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    walk(&file.ast.items, path, &mut diagnostics);
    diagnostics
}

fn walk(items: &[Item], path: &Path, diagnostics: &mut Vec<Diagnostic>) {
    let public = public_types(items);
    let mut trait_seen = BTreeSet::new();
    for item in items {
        if let Item::Impl(imp) = item
            && let Some(name) = type_name(&imp.self_ty)
            && public.contains(&name)
        {
            if imp.trait_.is_none() {
                if trait_seen.contains(&name) {
                    let (line, column) = position(imp.span());
                    diagnostics.push(Diagnostic::ian_lint(
                        path,
                        line,
                        column,
                        RULE,
                        format!("The inherent impl of `{name}` comes after a trait impl."),
                        "Put the inherent impl before the trait impls.",
                    ));
                }
            } else {
                trait_seen.insert(name);
            }
        }
        if let Item::Mod(module) = item
            && let Some((_, nested)) = &module.content
        {
            walk(nested, path, diagnostics);
        }
    }
}

fn public_types(items: &[Item]) -> BTreeSet<String> {
    items
        .iter()
        .filter_map(|item| {
            let (name, vis) = if let Item::Struct(defined) = item {
                (defined.ident.to_string(), &defined.vis)
            } else if let Item::Enum(defined) = item {
                (defined.ident.to_string(), &defined.vis)
            } else if let Item::Union(defined) = item {
                (defined.ident.to_string(), &defined.vis)
            } else {
                return None;
            };
            if matches!(vis, Visibility::Inherited) { None } else { Some(name) }
        })
        .collect()
}
