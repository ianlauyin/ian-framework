//! The rules that check the frontend package against the backend crate. The backend is only the reference: each
//! diagnostic is in the frontend.

pub mod ajax_handler;
pub(crate) mod ajax_pair;
pub mod ajax_path;
pub mod ajax_tree;
pub mod ajax_type;
pub mod ajax_view_tree;
pub mod error_message_sync;

#[cfg(test)]
pub(crate) mod tests {
    use std::path::Path;
    use std::rc::Rc;

    use ian_lint_core::diagnostic::Diagnostic;
    use ian_lint_core::file_tree::FileTree;
    use ian_lint_core::lint::rule::ProjectStructureDiagnose;

    /// The files of the frontend and the files of the backend. In `files`, a path of the backend starts with `backend`.
    pub(crate) fn sides(files: &FileTree) -> (FileTree, FileTree) {
        let mut frontend = files.clone();
        let mut backend = FileTree::default();
        frontend.files.retain(|path, file| {
            let Ok(path) = path.strip_prefix("backend") else { return true };
            backend.files.insert(path.to_path_buf(), Rc::clone(file));
            false
        });
        (frontend, backend)
    }

    pub(crate) fn check(diagnose: ProjectStructureDiagnose, files: &FileTree) -> Vec<Diagnostic> {
        let (frontend, backend) = sides(files);
        diagnose(Path::new(""), &frontend, &backend)
    }
}
