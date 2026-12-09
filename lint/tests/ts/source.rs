use std::path::{Path, PathBuf};

use ian_lint::file::ts::source::TsFile;

pub(crate) fn with_source<T>(path: &Path, source: &str, f: impl FnOnce(&TsFile) -> T) -> T {
    with_srcs(path, source, &[], f)
}

pub(crate) fn with_srcs<T>(
    path: &Path,
    source: &str,
    srcs: &[PathBuf],
    f: impl FnOnce(&TsFile) -> T,
) -> T {
    with_root(Path::new(""), path, source, srcs, f)
}

pub(crate) fn with_root<T>(
    root: &Path,
    path: &Path,
    source: &str,
    srcs: &[PathBuf],
    f: impl FnOnce(&TsFile) -> T,
) -> T {
    f(&TsFile::parse(root, path, source, srcs).expect("the source is parsed"))
}
