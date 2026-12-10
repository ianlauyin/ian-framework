// `{name}` is not a private static.
// Remove the visibility.
// Why a lint rule: A static is private. Visibility on a static exposes the value.

use std::path::{Path, PathBuf};

use syn::spanned::Spanned as _;

use crate::diagnostic::Diagnostic;
use crate::file::rs::{RsFile, position};
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "private-static",
    reason: "A static is private. Visibility on a static exposes the value.",
};

pub fn diagnose(path: &Path, file: &RsFile, _srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    walk(&file.ast.items, path, &mut diagnostics);
    diagnostics
}

fn walk(items: &[syn::Item], path: &Path, diagnostics: &mut Vec<Diagnostic>) {
    for item in items {
        match item {
            syn::Item::Static(item) => {
                report_static(&item.vis, &item.ident, path, diagnostics);
            }
            syn::Item::ForeignMod(item) => {
                for foreign in &item.items {
                    let syn::ForeignItem::Static(item) = foreign else {
                        continue;
                    };
                    report_static(&item.vis, &item.ident, path, diagnostics);
                }
            }
            syn::Item::Mod(item) => {
                let Some((_, nested)) = &item.content else {
                    continue;
                };
                walk(nested, path, diagnostics);
            }
            _ => {}
        }
    }
}

fn report_static(
    vis: &syn::Visibility,
    ident: &syn::Ident,
    path: &Path,
    diagnostics: &mut Vec<Diagnostic>,
) {
    if matches!(vis, syn::Visibility::Inherited) {
        return;
    }
    let (line, column) = position(vis.span());
    diagnostics.push(Diagnostic::new(
        path,
        line,
        column,
        RULE,
        format!("`{ident}` is not a private static."),
        "Remove the visibility.",
    ));
}
