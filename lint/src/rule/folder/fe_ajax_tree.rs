// The ajax file has no handler file `{path}`.
// Give the ajax file the path of the handler file, or put it in a folder with the path of the handler file.
// Why a lint rule: The ajax tree matches the router tree, so the path of a call gives its handler.

use std::path::{Path, PathBuf};

use crate::config::Side;
use crate::diagnostic::Diagnostic;
use crate::file_tree::{FileTree, file_name, without_dot};
use crate::rule::Rule;
use crate::rule::folder::FolderRule;

pub const RULE: Rule = Rule {
    id: "ajax-tree",
    reason: "The ajax tree matches the router tree, so the path of a call gives its handler.",
};

pub(crate) const FOLDER_RULE: FolderRule = FolderRule::new(Side::All, check);

pub fn check(path: &Path, files: &FileTree, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let folder = without_dot(path);
    if !srcs
        .iter()
        .any(|src| without_dot(src).join("util").join("ajax").join("api") == folder)
    {
        return Vec::new();
    }
    let routers: Vec<_> = files
        .dirs()
        .into_iter()
        .filter(|dir| {
            let dir = without_dot(dir);
            srcs.iter()
                .any(|src| without_dot(src).join("router").join("api") == dir)
        })
        .collect();
    let Some(first) = routers.first() else {
        return Vec::new();
    };
    let mut diagnostics = Vec::new();
    for file in files.files() {
        let Ok(relative) = file.strip_prefix(path) else {
            continue;
        };
        if !file_name(file).ends_with(".ts") {
            continue;
        }
        let handler = relative.with_extension("rs");
        if relative.ancestors().any(|place| {
            routers.iter().any(|router| {
                files.has_file(&router.join(place.with_extension("rs")))
                    && !files.has_dir(&router.join(place.with_extension("")))
            })
        }) {
            continue;
        }
        diagnostics.push(Diagnostic::new(
            file,
            1,
            1,
            RULE,
            format!(
                "The ajax file has no handler file `{}`.",
                first.join(&handler).display()
            ),
            "Give the ajax file the path of the handler file, or put it in a folder with the path of the handler file.",
        ));
    }
    diagnostics
}
