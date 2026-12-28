use std::path::PathBuf;

use ian_lint_core::file::File;
use ian_lint_core::file::rs::RsFile;
use ian_lint_core::file_tree::FileTree;

/// A tree of `.rs` files. Each file has the given source. A file with a different extension is `File::Other`.
pub(crate) fn tree_of(files: &[(&str, &str)]) -> FileTree {
    let files = files.iter().map(|(path, source)| {
        let path = PathBuf::from(path);
        let file = if path.extension().is_some_and(|extension| extension == "rs") {
            File::Rs {
                source: (*source).to_owned(),
                rs: RsFile::parse(source).expect("the source is parsed"),
            }
        } else {
            File::Other
        };
        (path, file.into())
    });
    FileTree { files: files.collect() }
}

/// A tree of empty files.
pub(crate) fn tree(paths: &[&str]) -> FileTree {
    let files: Vec<_> = paths.iter().map(|path| (*path, "")).collect();
    tree_of(&files)
}
