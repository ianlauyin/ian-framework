use std::path::{Path, PathBuf};

use ian_lint::diagnostic::Diagnostic;
use ian_lint::file::css::CssFile;
use ian_lint::rule::css::Diagnose;

pub(crate) fn with_source(path: &Path, source: &str, diagnose: Diagnose) -> Vec<Diagnostic> {
    with_srcs(path, source, &[], diagnose)
}

pub(crate) fn with_srcs(
    path: &Path,
    source: &str,
    srcs: &[PathBuf],
    diagnose: Diagnose,
) -> Vec<Diagnostic> {
    diagnose(path, &CssFile::parse(source), srcs)
}
