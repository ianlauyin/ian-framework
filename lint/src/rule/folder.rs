pub mod fe_ajax_tree;
pub mod fe_component_folder;
pub mod fe_module_folder;
pub mod fe_page_import;
pub mod rs_router_folder;

use std::path::PathBuf;

use crate::diagnostic::Diagnostic;
use crate::file_tree::FileTree;

/// A rule gets the file tree and the src folders of its side: it examines the paths itself, and it reads and parses
/// the files that it needs.
pub type Diagnose = fn(&FileTree, &[PathBuf]) -> Vec<Diagnostic>;

/// The `framework` ruleset has no folder rule.
pub const PROJECT_FE_RULES: [Diagnose; 3] = [fe_component_folder::diagnose, fe_module_folder::diagnose, fe_page_import::diagnose];

pub const PROJECT_BE_RULES: [Diagnose; 1] = [rs_router_folder::diagnose];

/// A rule for the two sides gets the src folders of the two sides.
pub const PROJECT_ALL_RULES: [Diagnose; 1] = [fe_ajax_tree::diagnose];

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::path::{Path, PathBuf};

    use crate::file::File;
    use crate::file::rs::RsFile;
    use crate::file::ts::TsFile;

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
}
