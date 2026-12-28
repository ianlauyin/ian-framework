use std::env;
use std::fs;
use std::path::Path;
use std::path::PathBuf;
use std::process;

use ian_lint_core::file_tree::FileTree;

/// A new folder for one test, with a file for each path and text.
fn temp_root(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let root = env::temp_dir().join(format!("ian-lint-file-tree-{name}-{}", process::id()));
    for (path, text) in files {
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    root
}

#[expect(clippy::unwrap_in_result, reason = "The helper panics when it cannot remove its folder.")]
fn walk(name: &str, files: &[(&str, &str)]) -> Result<Vec<PathBuf>, String> {
    let root = temp_root(name, files);
    let tree = FileTree::walk(&root);
    fs::remove_dir_all(root).unwrap();
    tree.map(|tree| tree.files.into_keys().collect())
}

#[test]
fn walk_keeps_each_file_with_its_path_from_the_root() {
    let paths = walk("kinds", &[("src/a.ts", ""), ("src/b.css", ""), ("public/c.png", ""), ("README.md", ""), ("package.json", "{}")]).unwrap();
    assert_eq!(paths, ["README.md", "package.json", "public/c.png", "src/a.ts", "src/b.css"].map(Path::new));
}

#[test]
fn walk_obeys_gitignore_without_a_git_folder() {
    let files = [
        (".gitignore", "node_modules/\ntarget/\n"),
        ("node_modules/pkg/a.ts", ""),
        ("src/node_modules/pkg/a.ts", ""),
        ("target/debug/a.ts", ""),
        ("src/util/x.ts", ""),
    ];
    let paths = walk("gitignore", &files).unwrap();
    assert_eq!(paths, [Path::new("src/util/x.ts")]);
}

#[test]
fn walk_of_a_root_that_it_cannot_read_is_an_error() {
    let root = env::temp_dir().join("ian-lint-file-tree-does-not-exist");
    assert!(FileTree::walk(&root).is_err());
}

#[test]
fn file_that_the_parser_cannot_read_stops_the_walk() {
    let error = walk("parse-error", &[("src/util/x.ts", "const a = (;"), ("src/util/y.ts", "")]).err();
    assert_eq!(error.as_deref(), Some("src/util/x.ts: The parser cannot read this file."));
}
