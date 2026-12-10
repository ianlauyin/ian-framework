use std::path::{Path, PathBuf};

use ian_lint::diagnostic::Diagnostic;
use ian_lint::file::ts::TsFile;
use ian_lint::rule::ts::Diagnose;

pub(crate) fn with_source(path: &Path, source: &str, diagnose: Diagnose) -> Vec<Diagnostic> {
    with_srcs(path, source, &[], diagnose)
}

pub(crate) fn with_srcs(
    path: &Path,
    source: &str,
    srcs: &[PathBuf],
    diagnose: Diagnose,
) -> Vec<Diagnostic> {
    let file = TsFile::parse(path, source).expect("the source is parsed");
    diagnose(path, &file, srcs)
}
