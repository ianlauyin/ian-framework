use std::path::Path;

use crate::diagnostic::Diagnostic;
use crate::file::path::PathExt as _;
use crate::file_tree::FileTree;
use crate::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "nested-crate",
    reason: Some("The crates of the workspace are adjacent folders, so each crate is easy to find and the linter checks it one time."),
};

pub fn diagnose(_root: &Path, files: &FileTree) -> Vec<Diagnostic> {
    let manifest = Path::new("Cargo.toml");
    let nested = files.files().filter(|(path, _)| path.name() == Some("Cargo.toml") && *path != manifest);
    nested
        .map(|(path, _)| {
            let folder = path.parent().unwrap_or(path).display();
            let fix = "Move the crate to a folder next to this crate, and add it to the members of the workspace.";
            Diagnostic::ian_lint(path, 1, 1, RULE, format!("The crate `{folder}` is inside a crate."), fix)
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
    fn a_crate_with_only_its_manifest_passes() {
        assert!(problems(&["Cargo.toml", "clippy.toml", "src/lib.rs"]).is_empty());
    }

    #[test]
    fn a_crate_inside_the_crate_fails() {
        assert_eq!(
            problems(&["Cargo.toml", "macros/Cargo.toml", "macros/src/lib.rs"]),
            [("macros/Cargo.toml".to_owned(), "The crate `macros` is inside a crate.".to_owned())]
        );
    }
}
