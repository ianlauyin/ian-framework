use std::path::Path;

use syn::Ident;
use syn::UseTree;
use syn::Visibility;

use crate::diagnostic::Diagnostic;
use crate::file::rs::RsFile;
use crate::file::rs::node::Node;
use crate::lint::rule::Rule;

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
                let start = alias.span().start();
                diagnostics.push(Diagnostic::ian_lint(
                    path,
                    start.line as u32,
                    start.column as u32 + 1,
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
    use super::*;

    use crate::lint::shared_rules::rs::tests::with_source;

    #[test]
    fn an_import_with_no_alias_passes() {
        let source = "\
use std::fmt::Write as _;
use axum::middleware;
use ian_framework_rs::exception::{Exception, Severity};
use crate::model::*;

fn run() {
    let _ = ian_framework_rs::http::middleware::layer();
}
";
        assert!(with_source(Path::new("src/app.rs"), source, diagnose).is_empty());
    }

    #[test]
    fn a_re_export_with_a_new_name_passes() {
        let source = "pub use crate::redis_get as get;\npub(crate) use crate::redis_set as set;\n";
        assert!(with_source(Path::new("src/redis.rs"), source, diagnose).is_empty());
    }

    #[test]
    fn an_import_with_an_alias_fails() {
        let source = "\
use axum::middleware as axum_middleware;
use ian_framework_rs::exception::{Exception as Error, Severity};
use ian_framework_rs as framework;
use {std::fs as std_fs};

fn run() {
    use tokio::fs as tokio_fs;
}
";
        let found = with_source(Path::new("src/app.rs"), source, diagnose);
        let lines: Vec<_> = found.iter().map(|item| item.line).collect();
        assert_eq!(lines, [1, 2, 3, 4, 7]);
        assert_eq!(found[0].rule.id, "no-import-alias");
        assert_eq!(found[0].problem, "This `use` gives an alias to an item.");
        assert_eq!(
            found[0].fix.as_deref().unwrap_or_default(),
            "Import the item with its name. If two items have the same name, do not import one of them: write its full path in the code."
        );
    }
}
