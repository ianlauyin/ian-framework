// The module folder has no `{name}`.
// Add `index.ts` for the code of the module and `type.ts` for its types.
// The `module` folder has no `index.ts`.
// Add `index.ts` for the module registration.
// The file `{name}` is directly in the `module` folder.
// Move the file into a module folder, or remove it.
// Why a lint rule: Each module is a folder, so a file imports the module by the folder name and its types from `type.ts`.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::place::{file_name, in_src, is_ts_name, without_dot};
use crate::file_tree::FileTree;
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "module-shape",
    reason: "Each module is a folder, so a file imports the module by the folder name and its types from `type.ts`.",
};

const FILES: [&str; 2] = ["index.ts", "type.ts"];

pub fn diagnose(files: &FileTree, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let folders = files.dirs().into_iter().filter(|path| in_src(path, srcs));
    folders
        .flat_map(|path| diagnose_folder(path, files, srcs))
        .collect()
}

fn diagnose_folder(path: &Path, files: &FileTree, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let path = without_dot(path);
    if srcs
        .iter()
        .any(|src| without_dot(src).join("module") == path)
    {
        return module_index(&path, files)
            .into_iter()
            .chain(direct_files(&path, files))
            .collect();
    }
    let Some(parent) = path.parent().map(without_dot) else {
        return Vec::new();
    };
    if !srcs
        .iter()
        .any(|src| without_dot(src).join("module") == parent)
    {
        return Vec::new();
    }
    FILES
        .iter()
        .filter(|name| !files.has_file(&path.join(name)))
        .map(|name| {
            Diagnostic::new(
                &path,
                1,
                1,
                RULE,
                format!("The module folder has no `{name}`."),
                "Add `index.ts` for the code of the module and `type.ts` for its types.",
            )
        })
        .collect()
}

fn module_index(path: &Path, files: &FileTree) -> Option<Diagnostic> {
    if files.has_file(&path.join("index.ts")) {
        return None;
    }
    Some(Diagnostic::new(
        path,
        1,
        1,
        RULE,
        "The `module` folder has no `index.ts`.",
        "Add `index.ts` for the module registration.",
    ))
}

fn direct_files(path: &Path, files: &FileTree) -> Vec<Diagnostic> {
    files
        .files()
        .filter(|file| file.parent() == Some(path))
        .filter(|file| is_ts_name(file_name(file)) && file_name(file) != "index.ts")
        .map(|file| {
            Diagnostic::new(
                file,
                1,
                1,
                RULE,
                format!(
                    "The file `{}` is directly in the `module` folder.",
                    file_name(file)
                ),
                "Move the file into a module folder, or remove it.",
            )
        })
        .collect()
}
