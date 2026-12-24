use std::path::Path;

use crate::diagnostic::Diagnostic;
use crate::file::path::PathExt as _;
use crate::file_tree::FileTree;
use crate::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "nested-package",
    reason: Some("The linter checks one package, and the rules for `src` do not check a package inside it."),
};

pub fn diagnose(_root: &Path, files: &FileTree) -> Vec<Diagnostic> {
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

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use crate::file::File;

    use super::*;

    fn problems(paths: &[&str]) -> Vec<(String, String)> {
        let files = paths.iter().map(|path| (PathBuf::from(path), File::Other.into()));
        let found = diagnose(Path::new(""), &FileTree { files: files.collect() });
        found.into_iter().map(|item| (item.path.display().to_string(), item.problem)).collect()
    }

    #[test]
    fn a_package_with_only_its_manifest_passes() {
        assert!(problems(&["package.json", "tsconfig.json", "src/index.tsx"]).is_empty());
    }

    #[test]
    fn a_package_inside_the_package_fails() {
        assert_eq!(
            problems(&["package.json", "widget/package.json", "widget/src/index.tsx"]),
            [("widget/package.json".to_owned(), "The package `widget` is inside a package.".to_owned())]
        );
    }
}
