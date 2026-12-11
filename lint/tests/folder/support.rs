use std::path::{Path, PathBuf};

use ian_lint::file::File;
use ian_lint::file::rs::RsFile;
use ian_lint::file::ts::TsFile;
use ian_lint::file_tree::FileTree;

/// A tree of `.ts`, `.tsx` and `.rs` files. Each file has the given source.
pub(crate) fn tree_of(files: &[(&str, &str)]) -> FileTree {
    let files = files.iter().map(|(path, source)| {
        let path = PathBuf::from(path);
        let source = (*source).to_owned();
        let file = if path.extension().is_some_and(|extension| extension == "rs") {
            let rs = RsFile::parse(&source).unwrap();
            File::Rs { source, rs }
        } else {
            let ts = TsFile::parse(Path::new(&path), &source).unwrap();
            File::Ts { source, ts }
        };
        (path, file)
    });
    FileTree { files: files.collect() }
}

/// A tree of empty files.
pub(crate) fn tree(paths: &[&str]) -> FileTree {
    let files: Vec<_> = paths.iter().map(|path| (*path, "")).collect();
    tree_of(&files)
}
