// The inherent impl of `{name}` is outside the file that defines `{name}`.
// Move the inherent impl into the file that defines `{name}`.
// Why a lint rule: The type and its methods stay in one file. A trait impl can be in another file.

use std::path::{Path, PathBuf};

use std::collections::BTreeSet;

use syn::Item;
use syn::spanned::Spanned as _;

use crate::diagnostic::Diagnostic;
use crate::file::rs::item::type_name;
use crate::file::rs::{RsFile, position};
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "inherent-impl",
    reason: "The type and its methods stay in one file. A trait impl can be in another file.",
};

pub fn diagnose(path: &Path, file: &RsFile, _srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    let mut defined = BTreeSet::new();
    collect_types(&file.ast.items, &mut defined);
    walk(&file.ast.items, &defined, path, &mut diagnostics);
    diagnostics
}

fn collect_types(items: &[Item], defined: &mut BTreeSet<String>) {
    for item in items {
        match item {
            Item::Struct(item) => {
                defined.insert(item.ident.to_string());
            }
            Item::Enum(item) => {
                defined.insert(item.ident.to_string());
            }
            Item::Union(item) => {
                defined.insert(item.ident.to_string());
            }
            Item::Mod(item) => {
                if let Some((_, nested)) = &item.content {
                    collect_types(nested, defined);
                }
            }
            _ => {}
        }
    }
}

fn walk(
    items: &[Item],
    defined: &BTreeSet<String>,
    path: &Path,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for item in items {
        if let Item::Impl(item) = item
            && item.trait_.is_none()
            && let Some(name) = type_name(&item.self_ty)
            && !defined.contains(&name)
        {
            let (line, column) = position(item.span());
            diagnostics.push(Diagnostic::new(
                path,
                line,
                column,
                RULE,
                format!("The inherent impl of `{name}` is outside the file that defines `{name}`."),
                format!("Move the inherent impl into the file that defines `{name}`."),
            ));
        }
        if let Item::Mod(item) = item
            && let Some((_, nested)) = &item.content
        {
            walk(nested, defined, path, diagnostics);
        }
    }
}
