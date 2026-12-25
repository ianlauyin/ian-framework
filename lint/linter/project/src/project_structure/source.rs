use std::path::Path;

use ian_lint_core::file::path::PathExt as _;
use ian_lint_core::file_tree::FileTree;

/// A file that a rule reads: a TypeScript file that is not a `.d.ts` file, a CSS file, or a Rust file.
pub(crate) fn is_source(path: &Path) -> bool {
    let name = path.name().unwrap_or_default();
    name.ends_with(".rs") || name.ends_with(".css") || ((name.ends_with(".ts") || name.ends_with(".tsx")) && !name.ends_with(".d.ts"))
}

/// The folder has a file that a rule reads below it. A folder with only other files, such as images, is not a folder
/// of the two trees.
pub(crate) fn has_source(files: &FileTree, dir: &Path) -> bool {
    files.files_below(dir).into_iter().any(is_source)
}
