use std::path::Path;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::path::PathExt as _;
use ian_lint_core::file_tree::FileTree;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "nested-package",
    reason: Some("The linter checks one package, and the rules for `src` do not check a package inside it."),
};

pub fn diagnose(files: &FileTree) -> Vec<Diagnostic> {
    let manifest = Path::new("package.json");
    let nested = files.files().filter(|(path, _)| path.name() == Some("package.json") && *path != manifest);
    nested
        .map(|(path, _)| {
            let folder = path.parent().unwrap_or(path).display();
            let fix = "Move the package to a folder next to this package.";
            Diagnostic::ian_lint(path, 1, 1, RULE, format!("The package `{folder}` is inside a package."), fix)
        })
        .collect()
}
