use std::path::PathBuf;
use std::rc::Rc;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::File;
use ian_lint_core::file::rs::RsFile;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::file_tree::FileTree;
use ian_lint_core::lint::rule::ProjectStructureDiagnose;

/// A tree of `.ts`, `.tsx` and `.rs` files. Each file has the given source. A file with a different extension is
/// `File::Other`.
pub(crate) fn tree_of(files: &[(&str, &str)]) -> FileTree {
    let files = files.iter().map(|(path, source)| {
        let path = PathBuf::from(path);
        let extension = path.extension().and_then(|extension| extension.to_str()).unwrap_or_default();
        let file = match extension {
            "rs" => File::Rs {
                source: (*source).to_owned(),
                rs: RsFile::parse(source).expect("the source is parsed"),
            },
            "ts" | "tsx" => File::Ts {
                ts: Box::new(TsFile::parse(&path, source).expect("the source is parsed")),
            },
            _ => File::Other,
        };
        (path, file.into())
    });
    FileTree { files: files.collect() }
}

/// Runs a rule on the two sides. In `files`, a path of the backend starts with `backend`.
pub(crate) fn check_sides(diagnose: ProjectStructureDiagnose, files: &FileTree) -> Vec<Diagnostic> {
    let mut frontend = files.clone();
    let mut backend = FileTree::default();
    frontend.files.retain(|path, file| {
        let Ok(path) = path.strip_prefix("backend") else { return true };
        backend.files.insert(path.to_path_buf(), Rc::clone(file));
        false
    });
    diagnose(&frontend, &backend)
}
