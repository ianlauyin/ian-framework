// The component folder has no `index.tsx`.
// Add an `index.tsx` that exports the component.
// Why a lint rule: Each component is a folder, so a file imports the component by the folder name.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::place::{in_src, without_dot};
use crate::file_tree::FileTree;
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "component-folder",
    reason: "Each component is a folder, so a file imports the component by the folder name.",
};

pub fn diagnose(files: &FileTree, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let folders = files.dirs().into_iter().filter(|path| in_src(path, srcs));
    folders
        .flat_map(|path| diagnose_folder(path, files, srcs))
        .collect()
}

fn diagnose_folder(path: &Path, files: &FileTree, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let Some(parent) = path.parent().map(without_dot) else {
        return Vec::new();
    };
    if !srcs
        .iter()
        .any(|src| without_dot(src).join("component") == parent)
        || files.has_file(&path.join("index.tsx"))
    {
        return Vec::new();
    }
    vec![Diagnostic::new(
        path,
        1,
        1,
        RULE,
        "The component folder has no `index.tsx`.",
        "Add an `index.tsx` that exports the component.",
    )]
}
