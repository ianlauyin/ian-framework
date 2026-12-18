// `{name}` is not a private static.
// Remove the visibility.
// Why a lint rule: A static is private. Visibility on a static exposes the value.

use std::path::{Path, PathBuf};

use syn::spanned::Spanned as _;

use crate::diagnostic::Diagnostic;
use crate::file::rs::{ParsedRustFile, position};
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "private-static",
    reason: Some("A static is private. Visibility on a static exposes the value."),
};

pub fn diagnose(path: &Path, file: &ParsedRustFile, _srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    scan_and_parse(&file.ast.items, path, &mut diagnostics);
    diagnostics
}

fn scan_and_parse(items: &[syn::Item], path: &Path, diagnostics: &mut Vec<Diagnostic>) {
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
            scan_and_parse(nested, path, diagnostics);
        }
    }
}

fn report_static(vis: &syn::Visibility, ident: &syn::Ident, path: &Path, diagnostics: &mut Vec<Diagnostic>) {
    if matches!(vis, syn::Visibility::Inherited) {
        return;
    }
    let (line, column) = position(vis.span());
    diagnostics.push(Diagnostic::ian_project_lint(
        path,
        line,
        column,
        RULE,
        format!("`{ident}` is not a private static."),
        "Remove the visibility.",
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostic::Diagnostic;
    use crate::rule::rs::tests::with_source;
    use std::path::Path;

    fn lint(source: &str) -> Vec<Diagnostic> {
        with_source(Path::new("src/lib.rs"), source, &[], diagnose)
    }

    #[test]
    fn a_private_static_passes() {
        let source = "\
static VALUE: i32 = 1;
const TEXT: &str = \"pub static VALUE: i32 = 1;\";
fn sample() {
    static LOCAL: i32 = 2;
}
";
        assert!(lint(source).is_empty());
    }

    #[test]
    fn a_public_static_fails() {
        let source = "\
pub static LEFT: i32 = 1;
pub(crate) static RIGHT: i32 = 2;
mod child {
    pub static INNER: i32 = 3;
}
extern \"C\" {
    pub static FOREIGN: i32;
}
";
        let found = lint(source);
        assert_eq!(found.len(), 4);
        assert_eq!(found[0].line, 1);
        assert_eq!(found[0].column, 1);
        assert_eq!(found[0].rule.id, "private-static");
        assert_eq!(found[0].problem, "`LEFT` is not a private static.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Remove the visibility.");
        assert_eq!(found[1].line, 2);
        assert_eq!(found[1].problem, "`RIGHT` is not a private static.");
        assert_eq!(found[2].line, 4);
        assert_eq!(found[2].column, 5);
        assert_eq!(found[2].problem, "`INNER` is not a private static.");
        assert_eq!(found[3].line, 7);
        assert_eq!(found[3].column, 5);
        assert_eq!(found[3].problem, "`FOREIGN` is not a private static.");
        assert!(found.iter().all(|item| item.fix.as_deref().unwrap_or_default() == found[0].fix.as_deref().unwrap_or_default()));
    }
}
