// This `use` is out of import order.
// Put the other crates first, then `ian_framework_rs::`, then `super::`, `self::`, and the child modules, then `crate::`.
// Why a lint rule: That order keeps the imports from each source in one place.

use std::path::{Path, PathBuf};

use std::collections::BTreeSet;

use syn::spanned::Spanned as _;
use syn::{Item, ItemUse, UseTree, Visibility};

use crate::diagnostic::Diagnostic;
use crate::file::rs::{RsFile, position};
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "import-order",
    reason: "That order keeps the imports from each source in one place.",
};

const OTHER: u8 = 0;
const FRAMEWORK: u8 = 1;
const SUPER: u8 = 2;
const CRATE: u8 = 3;
const FIX: &str = "Put the other crates first, then `ian_framework_rs::`, then `super::`, `self::`, and the child modules, then `crate::`.";

pub fn diagnose(path: &Path, file: &RsFile, _srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    walk(&file.ast.items, path, &mut diagnostics);
    diagnostics
}

fn walk(items: &[Item], path: &Path, diagnostics: &mut Vec<Diagnostic>) {
    let modules = module_names(items);
    let mut last_use: Option<u8> = None;
    let mut last_reexport: Option<u8> = None;
    for item in items {
        if let Item::Use(item) = item
            && let Some(group) = group(&item.tree, &modules)
        {
            let last = if matches!(item.vis, Visibility::Inherited) {
                &mut last_use
            } else {
                &mut last_reexport
            };
            check_use(item, group, last, path, diagnostics);
        }
        if let Item::Mod(module) = item
            && let Some((_, nested)) = &module.content
        {
            walk(nested, path, diagnostics);
        }
    }
}

fn check_use(
    item: &ItemUse,
    group: u8,
    last: &mut Option<u8>,
    path: &Path,
    diagnostics: &mut Vec<Diagnostic>,
) {
    if last.is_some_and(|previous| group < previous) {
        let (line, column) = position(item.span());
        diagnostics.push(Diagnostic::new(
            path,
            line,
            column,
            RULE,
            "This `use` is out of import order.",
            FIX,
        ));
    }
    *last = Some(last.map_or(group, |previous| previous.max(group)));
}

fn group(tree: &UseTree, modules: &BTreeSet<String>) -> Option<u8> {
    let ident = match tree {
        UseTree::Path(use_path) => &use_path.ident,
        UseTree::Name(name) => &name.ident,
        UseTree::Rename(name) => &name.ident,
        UseTree::Glob(_) | UseTree::Group(_) => return None,
    };
    Some(if ident == "ian_framework_rs" {
        FRAMEWORK
    } else if ident == "super" || ident == "self" || modules.contains(&ident.to_string()) {
        SUPER
    } else if ident == "crate" {
        CRATE
    } else {
        OTHER
    })
}

fn module_names(items: &[Item]) -> BTreeSet<String> {
    items
        .iter()
        .filter_map(|item| match item {
            Item::Mod(module) => Some(module.ident.to_string()),
            _ => None,
        })
        .collect()
}
