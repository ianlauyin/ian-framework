// The inherent impl of `{name}` is outside the file that defines `{name}`.
// Move the inherent impl into the file that defines `{name}`.
// Why a lint rule: The type and its methods stay in one file. A trait impl can be in another file.

use std::path::{Path, PathBuf};

use std::collections::BTreeSet;

use syn::spanned::Spanned as _;
use syn::{Item, ItemEnum, ItemStruct, ItemUnion};

use crate::diagnostic::Diagnostic;
use crate::file::rs::type_name::type_name;
use crate::file::rs::{ParsedRustFile, position};
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "inherent-impl-colocation",
    reason: Some("The type and its methods stay in one file. A trait impl can be in another file."),
};

pub fn diagnose(path: &Path, file: &ParsedRustFile, _srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    let mut defined = BTreeSet::new();
    collect_types(&file.ast.items, &mut defined);
    scan_and_parse(&file.ast.items, &defined, path, &mut diagnostics);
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

fn scan_and_parse(items: &[Item], defined: &BTreeSet<String>, path: &Path, diagnostics: &mut Vec<Diagnostic>) {
    for item in items {
        if let Item::Impl(item) = item
            && item.trait_.is_none()
            && let Some(name) = type_name(&item.self_ty)
            && !defined.contains(&name)
        {
            let (line, column) = position(item.span());
            diagnostics.push(Diagnostic::ian_project_lint(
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
            scan_and_parse(nested, defined, path, diagnostics);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rule::rs::tests::with_source;
    use std::path::Path;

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
        assert!(with_source(Path::new("api/src/tube.rs"), source, &[], diagnose).is_empty());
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
        let found = with_source(Path::new("api/src/other.rs"), source, &[], diagnose);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].line, 1);
        assert_eq!(found[0].rule.id, "inherent-impl-colocation");
        assert_eq!(found[0].problem, "The inherent impl of `Tube` is outside the file that defines `Tube`.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Move the inherent impl into the file that defines `Tube`.");
    }
}
