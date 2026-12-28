use std::path::Path;

use syn::Ident;
use syn::UseTree;
use syn::Visibility;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::rs::RsFile;
use ian_lint_core::file::rs::node::Node;
use ian_lint_core::file::rs::position::SpannedExt as _;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "no-import-alias",
    reason: Some("An item has the same name in each file."),
};

pub fn diagnose(path: &Path, file: &RsFile) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for node in &file.nodes {
        // A re-export with a new name sets the public name of the item.
        if let Node::Use(item) = node
            && matches!(item.vis, Visibility::Inherited)
        {
            for alias in aliases(&item.tree) {
                let (line, column) = alias.position();
                diagnostics.push(Diagnostic::ian_lint(
                    path,
                    line,
                    column,
                    RULE,
                    "This `use` gives an alias to an item.",
                    "Import the item with its name. If two items have the same name, do not import one of them: write its full path in the code.",
                ));
            }
        }
    }
    diagnostics
}

/// `as _` gives no name, thus it is not an alias.
fn aliases(tree: &UseTree) -> Vec<&Ident> {
    match tree {
        UseTree::Path(parent) => aliases(&parent.tree),
        UseTree::Group(group) => group.items.iter().flat_map(aliases).collect(),
        UseTree::Rename(item) if item.rename != "_" => vec![&item.rename],
        UseTree::Rename(_) | UseTree::Name(_) | UseTree::Glob(_) => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use syn::ItemUse;

    use super::aliases;

    #[test]
    fn aliases_are_the_new_names_at_each_depth() {
        let names = |source: &str| -> Vec<String> { aliases(&syn::parse_str::<ItemUse>(source).unwrap().tree).iter().map(ToString::to_string).collect() };
        assert_eq!(names("use a::{b as c, d::{e as f, g}, h as _};"), ["c", "f"]);
        assert!(names("use a::*;").is_empty());
    }
}
