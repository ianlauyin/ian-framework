use std::collections::BTreeSet;
use std::path::Path;

use syn::Ident;
use syn::Item;
use syn::ItemEnum;
use syn::ItemStruct;
use syn::Type;
use syn::spanned::Spanned as _;

use crate::diagnostic::Diagnostic;
use crate::file::rs::RsFile;
use crate::lint::rule::Rule;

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
            let start = item.span().start();
            let is_trait_impl = item.trait_.is_some();

            if group != Some(name) {
                diagnostics.push(Diagnostic::ian_lint(
                    path,
                    start.line as u32,
                    start.column as u32 + 1,
                    RULE,
                    format!("An impl of `{name}` is not in the group of its definition."),
                    "Put the impl after the definition, with no function or other type between them.",
                ));
                continue;
            }

            if trait_seen && !is_trait_impl {
                diagnostics.push(Diagnostic::ian_lint(
                    path,
                    start.line as u32,
                    start.column as u32 + 1,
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

#[cfg(test)]
mod tests {
    use super::*;

    use crate::lint::shared_rules::rs::tests::with_source;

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
";
        assert!(with_source(Path::new("src/tube.rs"), source, diagnose).is_empty());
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
        let found = with_source(Path::new("src/tube.rs"), source, diagnose);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].line, 9);
        assert_eq!(found[0].rule.id, "type-impl-group");
        assert_eq!(found[0].problem, "The inherent impl of `Tube` comes after a trait impl.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Put the inherent impl before the trait impls.");
    }

    #[test]
    fn an_impl_outside_the_group_of_its_definition_fails() {
        let source = "\
impl Tube {}

pub enum Tube {}

impl Tube {}

fn helper() {}

impl Clone for Tube {}

pub struct Ring;

struct Hidden;

impl Ring {}

fn other() {}

impl Hidden {}

impl Clone for String {}
";
        let found = with_source(Path::new("src/tube.rs"), source, diagnose);
        let problems: Vec<_> = found.iter().map(|diagnostic| (diagnostic.line, diagnostic.problem.as_str())).collect();
        assert_eq!(
            problems,
            [
                (1, "An impl of `Tube` is not in the group of its definition."),
                (9, "An impl of `Tube` is not in the group of its definition."),
                (15, "An impl of `Ring` is not in the group of its definition."),
                (19, "An impl of `Hidden` is not in the group of its definition."),
            ]
        );
    }

    #[test]
    fn a_const_in_the_group_passes() {
        let source = "\
pub struct Tube;

const LENGTH: u32 = 1;

impl Tube {}

impl Clone for Tube {}
";
        assert!(with_source(Path::new("src/tube.rs"), source, diagnose).is_empty());
    }
}
