use std::path::PathBuf;

use ian_lint_core::file::File;
use ian_lint_core::file_tree::FileTree;
use ian_lint_shared_rule::fe_structure::nested_package::diagnose;

fn problems(paths: &[&str]) -> Vec<(String, String)> {
    let files = paths.iter().map(|path| (PathBuf::from(path), File::Other.into()));
    let found = diagnose(&FileTree { files: files.collect() });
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
