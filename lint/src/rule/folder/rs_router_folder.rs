// The folder `{name}` is an access tier.
// Give the folder the name of its feature, and put the access tier in the module file of the feature.
// Why a lint rule: Each feature of the API is one folder or one file, so a new access tier or a new permission does not move a file.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::place::{file_name, in_src, without_dot};
use crate::file_tree::FileTree;
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "router-folder",
    reason: "Each feature of the API is one folder or one file, so a new access tier or a new permission does not move a file.",
};

const TIERS: [&str; 2] = ["public", "protected"];

pub fn diagnose(files: &FileTree, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let folders = files.dirs().into_iter().filter(|path| in_src(path, srcs));
    folders
        .flat_map(|path| diagnose_folder(path, srcs))
        .collect()
}

fn diagnose_folder(path: &Path, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let folder = without_dot(path);
    let name = file_name(path);
    if !TIERS.contains(&name)
        || !srcs.iter().any(|src| {
            let api = without_dot(src).join("router").join("api");
            folder != api && folder.starts_with(api)
        })
    {
        return Vec::new();
    }
    vec![Diagnostic::new(
        path,
        1,
        1,
        RULE,
        format!("The folder `{name}` is an access tier."),
        "Give the folder the name of its feature, and put the access tier in the module file of the feature.",
    )]
}
