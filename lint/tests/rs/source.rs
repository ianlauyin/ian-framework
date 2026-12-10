use std::path::{Path, PathBuf};

use ian_lint::diagnostic::Diagnostic;
use ian_lint::file::rs::RsFile;
use ian_lint::rule::rs::Diagnose;

pub(crate) fn with_source(
    path: &Path,
    source: &str,
    srcs: &[PathBuf],
    diagnose: Diagnose,
) -> Vec<Diagnostic> {
    let file = RsFile::parse(source).expect("the source is parsed");
    diagnose(path, &file, srcs)
}
