use std::path::Path;

use crate::file_tree::FileTree;

/// The folder of the frontend package and the folder of the backend crate, relative to the root. The path `.` is the
/// root. A side that is `None`, or that has no folder in the root, is not checked.
pub struct LintConfig<'a> {
    pub fe: Option<&'a Path>,
    pub be: Option<&'a Path>,
}

/// The folder of a side and its files.
pub(crate) type Side<'a> = (&'a Path, FileTree);

impl<'a> LintConfig<'a> {
    /// Reads the frontend and the backend. A root with no side is an error.
    pub(crate) fn read_sides(&self, root: &Path) -> Result<(Option<Side<'a>>, Option<Side<'a>>), String> {
        let read = |folder: Option<&'a Path>| -> Result<Option<Side<'a>>, String> {
            let Some(folder) = folder.filter(|folder| root.join(folder).is_dir()) else { return Ok(None) };
            let files = FileTree::walk(&root.join(folder)).map_err(|error| format!("{}: {error}", folder.display()))?;
            Ok(Some((folder, files)))
        };
        let sides = (read(self.fe)?, read(self.be)?);
        if matches!(sides, (None, None)) {
            return Err(format!("{}: The root has no frontend folder and no backend folder.", root.display()));
        }
        Ok(sides)
    }
}
