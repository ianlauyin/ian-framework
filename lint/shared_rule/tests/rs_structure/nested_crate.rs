use std::path::PathBuf;

use ian_lint_core::file::File;
use ian_lint_core::file_tree::FileTree;
use ian_lint_shared_rule::rs_structure::nested_crate::diagnose;

fn problems(paths: &[&str]) -> Vec<(String, String)> {
    let files = paths.iter().map(|path| (PathBuf::from(path), File::Other.into()));
    let found = diagnose(&FileTree { files: files.collect() });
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
