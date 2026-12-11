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
    reason: Some("A static is private. Visibility on a static exposes the value."),
};

pub fn diagnose(path: &Path, file: &RsFile, _srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    walk(&file.ast.items, path, &mut diagnostics);
    diagnostics
}

fn walk(items: &[syn::Item], path: &Path, diagnostics: &mut Vec<Diagnostic>) {
    for item in items {
        if let syn::Item::Static(found) = item {
            report_static(&found.vis, &found.ident, path, diagnostics);
        } else if let syn::Item::ForeignMod(block) = item {
            for foreign in &block.items {
                let syn::ForeignItem::Static(found) = foreign else {
                    continue;
                };
                report_static(&found.vis, &found.ident, path, diagnostics);
            }
        } else if let syn::Item::Mod(module) = item
            && let Some((_, nested)) = &module.content
        {
            walk(nested, path, diagnostics);
        }
    }
}

fn report_static(vis: &syn::Visibility, ident: &syn::Ident, path: &Path, diagnostics: &mut Vec<Diagnostic>) {
    if matches!(vis, syn::Visibility::Inherited) {
        return;
    }
    let (line, column) = position(vis.span());
    diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, format!("`{ident}` is not a private static."), "Remove the visibility."));
}
