use std::collections::BTreeSet;
use std::path::Path;

use syn::Ident;
use syn::Item;
use syn::ItemEnum;
use syn::ItemStruct;
use syn::Type;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::rs::RsFile;
use ian_lint_core::file::rs::position::SpannedExt as _;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "type-impl-group",
    reason: Some("A type is one group: the definition, the inherent impl, then the trait impls."),
};

pub fn diagnose(path: &Path, file: &RsFile) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for items in file.modules() {
        let defined: BTreeSet<&Ident> = items.iter().filter_map(definition).collect();
        let mut group = None;
        let mut trait_seen = false;
        for item in items {
            if let Some(name) = definition(item) {
                group = Some(name);
                trait_seen = false;
            } else if matches!(item, Item::Fn(_)) {
                group = None;
            }
            let Item::Impl(item) = item else { continue };
            let Type::Path(ty) = &*item.self_ty else { continue };
            let Some(name) = ty.path.segments.last().map(|segment| &segment.ident).filter(|name| defined.contains(name)) else {
                continue;
            };
            let (line, column) = item.position();
            let is_trait_impl = item.trait_.is_some();

            if group != Some(name) {
                diagnostics.push(Diagnostic::ian_lint(
                    path,
                    line,
                    column,
                    RULE,
                    format!("An impl of `{name}` is not in the group of its definition."),
                    "Put the impl after the definition, with no function or other type between them.",
                ));
                continue;
            }

            if trait_seen && !is_trait_impl {
                diagnostics.push(Diagnostic::ian_lint(
                    path,
                    line,
                    column,
                    RULE,
                    format!("The inherent impl of `{name}` comes after a trait impl."),
                    "Put the inherent impl before the trait impls.",
                ));
            }

            if is_trait_impl {
                trait_seen = true;
            }
        }
    }
    diagnostics
}

const fn definition(item: &Item) -> Option<&Ident> {
    if let Item::Struct(ItemStruct { ident, .. }) | Item::Enum(ItemEnum { ident, .. }) = item {
        Some(ident)
    } else {
        None
    }
}
