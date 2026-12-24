use std::path::Path;
use std::path::PathBuf;

use ian_lint_core::file::File;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::file_tree::FileTree;
use ian_lint_core::lint::rule::StructureDiagnose;

/// The errors of one rule for a tree with an empty TypeScript file at each path, as `<path> <problem> | <fix>`.
pub(crate) fn check(diagnose: StructureDiagnose, paths: &[&str]) -> Vec<String> {
    let files = paths.iter().map(|path| {
        let path = PathBuf::from(path);
        let ts = TsFile::parse(&path, "").expect("the source is parsed");
        (path, File::Ts { ts: Box::new(ts) }.into())
    });
    diagnose(Path::new(""), &FileTree { files: files.collect() })
        .into_iter()
        .map(|diagnostic| format!("{} {} | {}", diagnostic.path.display(), diagnostic.problem, diagnostic.fix.unwrap_or_default()))
        .collect()
}
