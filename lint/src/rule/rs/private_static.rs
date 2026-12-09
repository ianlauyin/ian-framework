// `{name}` is not a private static.
// Remove the visibility.
// Why a lint rule: A static is private. Visibility on a static exposes the value.

use syn::spanned::Spanned as _;

use crate::diagnostic::Diagnostic;
use crate::file::rs::source::RsFile;
use crate::rule::Rule;
use crate::rule::report::RuleReport;
use crate::rule::rs::RsRule;

pub const RULE: Rule = Rule {
    id: "private-static",
    reason: "A static is private. Visibility on a static exposes the value.",
};

pub(crate) const RS_RULE: RsRule = RsRule::file(check);

pub fn check(file: &RsFile) -> Vec<Diagnostic> {
    let Some(ast) = file.ast else {
        return Vec::new();
    };
    let mut report = RuleReport::new(file.path, file.source, RULE);
    walk(&ast.items, &mut report);
    report.finish()
}

fn walk(items: &[syn::Item], report: &mut RuleReport<'_>) {
    for item in items {
        match item {
            syn::Item::Static(item) => {
                report_static(&item.vis, &item.ident, report);
            }
            syn::Item::ForeignMod(item) => {
                for foreign in &item.items {
                    let syn::ForeignItem::Static(item) = foreign else {
                        continue;
                    };
                    report_static(&item.vis, &item.ident, report);
                }
            }
            syn::Item::Mod(item) => {
                let Some((_, nested)) = &item.content else {
                    continue;
                };
                walk(nested, report);
            }
            _ => {}
        }
    }
}

fn report_static(vis: &syn::Visibility, ident: &syn::Ident, report: &mut RuleReport<'_>) {
    if matches!(vis, syn::Visibility::Inherited) {
        return;
    }
    report.at_span(
        vis.span(),
        format!("`{ident}` is not a private static."),
        "Remove the visibility.",
    );
}
