// The folder `{name}` is an access tier.
// Give the folder the name of its feature, and put the access tier in the module file of the feature.
// Why a lint rule: Each feature of the API is one folder or one file, so a new access tier or a new permission does not move a file.

use std::path::{Path, PathBuf};

use crate::config::Side;
use crate::diagnostic::Diagnostic;
use crate::file_tree::{FileTree, file_name, without_dot};
use crate::rule::Rule;
use crate::rule::folder::FolderRule;

pub const RULE: Rule = Rule {
    id: "router-folder",
    reason: "Each feature of the API is one folder or one file, so a new access tier or a new permission does not move a file.",
};

const TIERS: [&str; 2] = ["public", "protected"];

pub(crate) const FOLDER_RULE: FolderRule = FolderRule::new(Side::Be, check);

pub fn check(path: &Path, _files: &FileTree, srcs: &[PathBuf]) -> Vec<Diagnostic> {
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
