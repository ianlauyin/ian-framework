use std::collections::BTreeSet;
use std::path::Path;

use syn::Ident;
use syn::Item;
use syn::UseTree;
use syn::Visibility;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::rs::RsFile;
use ian_lint_core::file::rs::position::SpannedExt as _;
use ian_lint_core::lint::rule::Rule;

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
            let (line, column) = item.position();
            diagnostics.push(Diagnostic::ian_lint(
                path,
                line,
                column,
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
    use syn::Item;

    use super::Group;
    use super::child_modules;
    use super::group_of;

    #[test]
    fn child_modules_are_the_names_of_the_modules() {
        let items = syn::parse_file("mod a;\nmod b {}\nfn c() {}\n").unwrap().items;
        assert!(child_modules(&items).into_iter().eq(["a", "b"]));
    }

    #[test]
    fn group_of_reads_the_first_name() {
        let group = |source: &str| {
            let items = syn::parse_file(&format!("mod child;\nuse {source};\n")).unwrap().items;
            let Some(Item::Use(item)) = items.last() else { panic!("the last item is a `use`") };
            group_of(&item.tree, &child_modules(&items))
        };
        assert!(group("std::fs") == Some(Group::OtherCrate));
        assert!(group("syn as parser") == Some(Group::OtherCrate));
        assert!(group("ian_framework_rs::env") == Some(Group::Framework));
        assert!(group("crate::db") == Some(Group::Crate));
        assert!(group("super::db") == Some(Group::Relative));
        assert!(group("self::db") == Some(Group::Relative));
        assert!(group("child::Name") == Some(Group::Relative));
        assert!(group("{a, b}").is_none());
    }
}
