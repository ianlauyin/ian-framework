use std::path::PathBuf;

use ian_lint_core::file::File;
use ian_lint_core::file_tree::FileTree;
use ian_lint_core::lint::rule::FolderDiagnose;

/// The errors of one rule for a tree with an empty file at each path, as `<path> <problem> | <fix>`.
pub(crate) fn check(diagnose: FolderDiagnose, paths: &[&str]) -> Vec<String> {
    let files = paths.iter().map(|path| {
        let path = PathBuf::from(path);
        let file = File::parse(&path, String::new()).expect("the source is parsed");
        (path, file)
    });
    diagnose(&FileTree { files: files.collect() })
        .into_iter()
        .map(|diagnostic| format!("{} {} | {}", diagnostic.path.display(), diagnostic.problem, diagnostic.fix.unwrap_or_default()))
        .collect()
}
