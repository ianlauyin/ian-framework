// This `use` is out of import order.
// Put the other crates first, then `ian_framework_backend::`, then `super::`, `self::`, and the child modules, then `crate::`.
// Why a lint rule: That order keeps the imports from each source in one place.

use std::path::{Path, PathBuf};

use std::collections::BTreeSet;

use syn::spanned::Spanned as _;
use syn::{Item, ItemUse, UseTree, Visibility};

use crate::diagnostic::Diagnostic;
use crate::file::rs::{ParsedRustFile, position};
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "import-order",
    reason: Some("That order keeps the imports from each source in one place."),
};

const OTHER: u8 = 0;
const FRAMEWORK: u8 = 1;
const SUPER: u8 = 2;
const CRATE: u8 = 3;
const FIX: &str = "Put the other crates first, then `ian_framework_backend::`, then `super::`, `self::`, and the child modules, then `crate::`.";

pub fn diagnose(path: &Path, file: &ParsedRustFile, _srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    scan_and_parse(&file.ast.items, path, &mut diagnostics);
    diagnostics
}

fn scan_and_parse(items: &[Item], path: &Path, diagnostics: &mut Vec<Diagnostic>) {
    let modules = module_names(items);
    let mut last_use: Option<u8> = None;
    let mut last_reexport: Option<u8> = None;
    for item in items {
        if let Item::Use(item) = item
            && let Some(group) = group(&item.tree, &modules)
        {
            let last = if matches!(item.vis, Visibility::Inherited) { &mut last_use } else { &mut last_reexport };
            check_use(item, group, last, path, diagnostics);
        }
        if let Item::Mod(module) = item
            && let Some((_, nested)) = &module.content
        {
            scan_and_parse(nested, path, diagnostics);
        }
    }
}

fn check_use(item: &ItemUse, group: u8, last: &mut Option<u8>, path: &Path, diagnostics: &mut Vec<Diagnostic>) {
    if last.is_some_and(|previous| group < previous) {
        let (line, column) = position(item.span());
        diagnostics.push(Diagnostic::ian_project_lint(path, line, column, RULE, "This `use` is out of import order.", FIX));
    }
    *last = Some(last.map_or(group, |previous| previous.max(group)));
}

fn group(tree: &UseTree, modules: &BTreeSet<String>) -> Option<u8> {
    let ident = match tree {
        UseTree::Path(use_path) => &use_path.ident,
        UseTree::Name(name) => &name.ident,
        UseTree::Rename(name) => &name.ident,
        UseTree::Glob(_) | UseTree::Group(_) => return None,
    };
    Some(if ident == "ian_framework_backend" {
        FRAMEWORK
    } else if ident == "super" || ident == "self" || modules.contains(&ident.to_string()) {
        SUPER
    } else if ident == "crate" {
        CRATE
    } else {
        OTHER
    })
}

fn module_names(items: &[Item]) -> BTreeSet<String> {
    items
        .iter()
        .filter_map(|item| if let Item::Mod(module) = item { Some(module.ident.to_string()) } else { None })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rule::rs::tests::with_source;
    use std::path::Path;

    const FIX: &str = "Put the other crates first, then `ian_framework_backend::`, then `super::`, `self::`, and the child modules, then `crate::`.";

    #[test]
    fn imports_in_import_order_pass() {
        let source = "\
use std::fmt;
use serde::Serialize;

use ian_framework_backend::auth::{SessionConfig, SessionStore};
use ian_framework_backend::AppError;

use super::child::Name;

use crate::store::Store;

pub use std::fmt::Debug;
pub use crate::store::Inner;
";
        assert!(with_source(Path::new("api/src/name.rs"), source, &[], diagnose).is_empty());
    }

    #[test]
    fn imports_out_of_import_order_fail() {
        let source = "\
use crate::store::Store;
use super::child::Name;
use ian_framework_backend::AppError;
use std::fmt;
use crate::store::Inner;
";
        let found = with_source(Path::new("api/src/name.rs"), source, &[], diagnose);
        let lines: Vec<_> = found.iter().map(|item| item.line).collect();
        assert_eq!(lines, vec![2, 3, 4]);
        assert_eq!(found[0].rule.id, "import-order");
        assert_eq!(found[0].problem, "This `use` is out of import order.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), FIX);
        assert!(found.iter().all(|item| item.problem == found[0].problem));
        assert!(found.iter().all(|item| item.fix.as_deref().unwrap_or_default() == found[0].fix.as_deref().unwrap_or_default()));
    }

    #[test]
    fn a_framework_import_after_a_super_import_fails() {
        let source = "\
use super::child::Name;
use ian_framework_backend::AppError;
";
        let found = with_source(Path::new("api/src/name.rs"), source, &[], diagnose);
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
        let found = with_source(Path::new("api/src/name.rs"), source, &[], diagnose);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].line, 3);
    }

    #[test]
    fn a_child_module_import_is_in_the_super_group() {
        let source = "\
mod child;

use std::fmt;
use super::error::Code;
use child::Name;
use self::child::Inner;
use crate::store::Store;
";
        assert!(with_source(Path::new("api/src/name.rs"), source, &[], diagnose).is_empty());
    }

    #[test]
    fn a_child_module_import_after_a_crate_import_fails() {
        let source = "\
mod child;

use crate::store::Store;
use child::Name;
";
        let found = with_source(Path::new("api/src/name.rs"), source, &[], diagnose);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].line, 4);
    }
}
