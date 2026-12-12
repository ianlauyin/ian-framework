// The braces of this `use` contain `self`.
// Import only the module.
// Why a lint rule: One `use` imports one thing. The module path shows the source of each item.

use std::path::{Path, PathBuf};

use syn::visit::Visit;
use syn::{ItemUse, UseName, UseRename, UseTree};

use crate::diagnostic::Diagnostic;
use crate::file::rs::{RsFile, position};
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "no-self-import",
    reason: Some("One `use` imports one thing. The module path shows the source of each item."),
};

pub fn diagnose(path: &Path, file: &RsFile, _srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let mut pass = Pass { path, diagnostics: Vec::new() };
    pass.visit_file(&file.ast);
    pass.diagnostics
}

struct Pass<'a> {
    path: &'a Path,
    diagnostics: Vec<Diagnostic>,
}

impl Visit<'_> for Pass<'_> {
    fn visit_item_use(&mut self, item: &ItemUse) {
        report_use(&item.tree, false, self.path, &mut self.diagnostics);
    }
}

fn report_use(tree: &UseTree, in_braces: bool, path: &Path, diagnostics: &mut Vec<Diagnostic>) {
    match tree {
        UseTree::Path(use_path) => report_use(&use_path.tree, in_braces, path, diagnostics),
        UseTree::Group(group) => {
            for item in &group.items {
                report_use(item, true, path, diagnostics);
            }
        }
        UseTree::Name(UseName { ident }) | UseTree::Rename(UseRename { ident, .. }) => {
            if in_braces && ident == "self" {
                report_self(path, diagnostics, ident.span());
            }
        }
        UseTree::Glob(_) => {}
    }
}

fn report_self(path: &Path, diagnostics: &mut Vec<Diagnostic>, span: proc_macro2::Span) {
    let (line, column) = position(span);
    diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, "The braces of this `use` contain `self`.", "Import only the module."));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rule::rs::tests::with_source;
    use std::path::Path;

    #[test]
    fn a_use_without_self_in_braces_passes() {
        let source = "\
use std::fmt;
use std::fmt::{Debug, Display};
use self::child::Inner;
use crate::app::*;
";
        assert!(with_source(Path::new("api/src/app.rs"), source, &[], diagnose).is_empty());
    }

    #[test]
    fn self_in_the_braces_of_a_use_fails() {
        let source = "\
use std::fmt::{self, Debug};
use std::{io::{self as input, Read}, fs};

fn run() {
    use std::path::{self};
}
";
        let found = with_source(Path::new("api/src/app.rs"), source, &[], diagnose);
        let lines: Vec<_> = found.iter().map(|item| item.line).collect();
        assert_eq!(lines, [1, 2, 5]);
        assert_eq!(found[0].column, 16);
        assert_eq!(found[0].rule.id, "no-self-import");
        assert_eq!(found[0].problem, "The braces of this `use` contain `self`.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Import only the module.");
    }
}
