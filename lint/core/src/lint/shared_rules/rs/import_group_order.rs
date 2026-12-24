use std::collections::BTreeSet;
use std::path::Path;

use syn::Ident;
use syn::Item;
use syn::UseTree;
use syn::Visibility;
use syn::spanned::Spanned as _;

use crate::diagnostic::Diagnostic;
use crate::file::rs::RsFile;
use crate::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "import-group-order",
    reason: Some("That order keeps the imports from each source in one place."),
};

/// The source of an import. The order of the variants is the import order.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Group {
    OtherCrate,
    Framework,
    Crate,
    Relative,
}

pub fn diagnose(path: &Path, file: &RsFile) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for items in file.modules() {
        let child_modules = child_modules(items);
        let mut last_use = Group::OtherCrate;
        let mut last_reexport = Group::OtherCrate;
        for item in items {
            let Item::Use(item) = item else { continue };
            let Some(group) = group_of(&item.tree, &child_modules) else { continue };
            let is_reexport = !matches!(item.vis, Visibility::Inherited);
            let last = if is_reexport { &mut last_reexport } else { &mut last_use };

            if group >= *last {
                *last = group;
                continue;
            }
            let start = item.span().start();
            diagnostics.push(Diagnostic::ian_lint(
                path,
                start.line as u32,
                start.column as u32 + 1,
                RULE,
                "This `use` is out of import order.",
                "Put the other crates first, then `ian_framework_rs::`, then `crate::`, then `super::`, `self::`, and the child modules.",
            ));
        }
    }
    diagnostics
}

/// A `use` that starts with braces or with `*` has no group.
fn group_of(tree: &UseTree, child_modules: &BTreeSet<&Ident>) -> Option<Group> {
    let first = match tree {
        UseTree::Path(path) => &path.ident,
        UseTree::Name(name) => &name.ident,
        UseTree::Rename(rename) => &rename.ident,
        UseTree::Glob(_) | UseTree::Group(_) => return None,
    };
    let group = if first == "ian_framework_rs" {
        Group::Framework
    } else if first == "crate" {
        Group::Crate
    } else if first == "super" || first == "self" || child_modules.contains(first) {
        Group::Relative
    } else {
        Group::OtherCrate
    };
    Some(group)
}

fn child_modules(items: &[Item]) -> BTreeSet<&Ident> {
    items.iter().filter_map(|item| if let Item::Mod(module) = item { Some(&module.ident) } else { None }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::lint::shared_rules::rs::tests::with_source;

    #[test]
    fn imports_in_import_order_pass() {
        let source = "\
use std::fmt;
use serde::Serialize;

use ian_framework_rs::auth::{SessionConfig, SessionStore};
use ian_framework_rs::Exception;

use crate::store::Store;

use super::child::Name;

pub use std::fmt::Debug;
pub use crate::store::Inner;
";
        assert!(with_source(Path::new("src/name.rs"), source, diagnose).is_empty());
    }

    #[test]
    fn imports_out_of_import_order_fail() {
        let source = "\
use super::child::Name;
use crate::store::Store;
use ian_framework_rs::Exception;
use std::fmt;
use super::child::Inner;
";
        let found = with_source(Path::new("src/name.rs"), source, diagnose);
        let lines: Vec<_> = found.iter().map(|item| item.line).collect();
        assert_eq!(lines, vec![2, 3, 4]);
        assert_eq!(found[0].rule.id, "import-group-order");
        assert_eq!(found[0].problem, "This `use` is out of import order.");
        assert_eq!(
            found[0].fix.as_deref().unwrap_or_default(),
            "Put the other crates first, then `ian_framework_rs::`, then `crate::`, then `super::`, `self::`, and the child modules."
        );
        assert!(found.iter().all(|item| item.problem == found[0].problem));
        assert!(found.iter().all(|item| item.fix.as_deref().unwrap_or_default() == found[0].fix.as_deref().unwrap_or_default()));
    }

    #[test]
    fn a_framework_import_after_a_crate_import_fails() {
        let source = "\
use crate::store::Store;
use ian_framework_rs::Exception;
";
        let found = with_source(Path::new("src/name.rs"), source, diagnose);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].line, 2);
    }

    #[test]
    fn an_import_in_an_inline_module_is_checked() {
        let source = "\
mod inner {
    use crate::store::Store;
    use std::fmt;
}
";
        let found = with_source(Path::new("src/name.rs"), source, diagnose);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].line, 3);
    }

    #[test]
    fn a_child_module_import_is_in_the_super_group() {
        let source = "\
mod child;

use std::fmt;
use crate::store::Store;
use super::error::Code;
use child::Name;
use self::child::Inner;
";
        assert!(with_source(Path::new("src/name.rs"), source, diagnose).is_empty());
    }

    #[test]
    fn a_crate_import_after_a_child_module_import_fails() {
        let source = "\
mod child;

use child::Name;
use crate::store::Store;
";
        let found = with_source(Path::new("src/name.rs"), source, diagnose);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].line, 4);
    }
}
