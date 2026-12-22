use std::collections::BTreeSet;
use std::path::Path;

use syn::spanned::Spanned as _;
use syn::{Item, ItemEnum, ItemStruct, ItemUnion, Type};

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::rs::RsFile;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "inherent-impl",
    reason: Some("The type and its methods stay in one file. A trait impl can be in another file."),
};

pub fn diagnose(path: &Path, file: &RsFile) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    let mut defined = BTreeSet::new();
    collect_types(&file.ast.items, &mut defined);
    walk(&file.ast.items, &defined, path, &mut diagnostics);
    diagnostics
}

fn collect_types(items: &[Item], defined: &mut BTreeSet<String>) {
    for item in items {
        if let Item::Struct(ItemStruct { ident, .. }) | Item::Enum(ItemEnum { ident, .. }) | Item::Union(ItemUnion { ident, .. }) = item {
            defined.insert(ident.to_string());
        } else if let Item::Mod(module) = item
            && let Some((_, nested)) = &module.content
        {
            collect_types(nested, defined);
        }
    }
}

fn walk(items: &[Item], defined: &BTreeSet<String>, path: &Path, diagnostics: &mut Vec<Diagnostic>) {
    for item in items {
        if let Item::Impl(item) = item
            && item.trait_.is_none()
            && let Type::Path(ty) = &*item.self_ty
            && let Some(name) = ty.path.segments.last().map(|segment| segment.ident.to_string())
            && !defined.contains(&name)
        {
            let start = item.span().start();
            diagnostics.push(Diagnostic::ian_lint(
                path,
                start.line as u32,
                start.column as u32 + 1,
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rs::tests::with_source;

    #[test]
    fn an_inherent_impl_in_the_defining_file_passes() {
        let source = "\
struct Tube;

impl Tube {
    fn new() -> Self {
        Self
    }
}

impl std::fmt::Debug for Other {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(\"other\")
    }
}
";
        assert!(with_source(Path::new("src/tube.rs"), source, diagnose).is_empty());
    }

    #[test]
    fn an_inherent_impl_outside_the_defining_file_fails() {
        let source = "\
impl Tube {
    fn new() -> Self {
        Self
    }
}
";
        let found = with_source(Path::new("src/other.rs"), source, diagnose);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].line, 1);
        assert_eq!(found[0].rule.id, "inherent-impl");
        assert_eq!(found[0].problem, "The inherent impl of `Tube` is outside the file that defines `Tube`.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Move the inherent impl into the file that defines `Tube`.");
    }
}
