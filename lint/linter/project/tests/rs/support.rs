use std::path::Path;
use std::path::PathBuf;

use ian_lint_core::file::File;
use ian_lint_core::file::rs::RsFile;
use ian_lint_core::file_tree::FileTree;
use ian_lint_core::lint::check_rs;
use ian_lint_core::lint::rule::RsDiagnose;
use ian_lint_core::lint::rule::Rules;

/// The errors of one rule for one file, as `<line> <problem> | <fix>`. An ignore comment in the source is obeyed.
pub(crate) fn check(path: &str, diagnose: RsDiagnose, source: &str) -> Vec<String> {
    let path = PathBuf::from(path);
    let file = File::Rs {
        source: source.to_owned(),
        rs: RsFile::parse(source).expect("the source is parsed"),
    };
    let files = FileTree { files: [(path, file.into())].into() };
    check_rs(Path::new(""), &files, &[&Rules { rs: &[diagnose], ..Rules::default() }])
        .into_iter()
        .map(|diagnostic| format!("{} {} | {}", diagnostic.line, diagnostic.problem, diagnostic.fix.unwrap_or_default()))
        .collect()
}
