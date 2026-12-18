// The inherent impl of `{name}` comes after a trait impl.
// Put the inherent impl before the trait impls.
// Why a lint rule: The methods of a public type come before the trait impls.

use std::path::{Path, PathBuf};

use std::collections::BTreeSet;

use syn::spanned::Spanned as _;
use syn::{Item, Visibility};

use crate::diagnostic::Diagnostic;
use crate::file::rs::type_name::type_name;
use crate::file::rs::{ParsedRustFile, position};
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "inherent-before-trait-impls",
    reason: Some("The methods of a public type come before the trait impls."),
};

pub fn diagnose(path: &Path, file: &ParsedRustFile, _srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    scan_and_parse(&file.ast.items, path, &mut diagnostics);
    diagnostics
}

fn scan_and_parse(items: &[Item], path: &Path, diagnostics: &mut Vec<Diagnostic>) {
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
                    diagnostics.push(Diagnostic::ian_project_lint(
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
            scan_and_parse(nested, path, diagnostics);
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rule::rs::tests::with_source;
    use std::path::Path;

    #[test]
    fn an_inherent_impl_before_a_trait_impl_passes() {
        let source = "\
pub struct Tube;

impl Tube {
    fn new() -> Self {
        Self
    }
}

impl std::fmt::Debug for Tube {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(\"tube\")
    }
}

impl std::fmt::Display for Tube {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(\"tube\")
    }
}

struct Hidden;

impl std::fmt::Debug for Hidden {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(\"hidden\")
    }
}

impl Hidden {
    fn new() -> Self {
        Self
    }
}
";
        assert!(with_source(Path::new("api/src/tube.rs"), source, &[], diagnose).is_empty());
    }

    #[test]
    fn an_inherent_impl_after_a_trait_impl_fails() {
        let source = "\
pub struct Tube;

impl std::fmt::Debug for Tube {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(\"tube\")
    }
}

impl Tube {
    fn new() -> Self {
        Self
    }
}
";
        let found = with_source(Path::new("api/src/tube.rs"), source, &[], diagnose);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].line, 9);
        assert_eq!(found[0].rule.id, "inherent-before-trait-impls");
        assert_eq!(found[0].problem, "The inherent impl of `Tube` comes after a trait impl.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Put the inherent impl before the trait impls.");
    }
}
