use std::path::{Path, PathBuf};

use crate::file::File;
use crate::file::place::{file_name, without_dot};
use crate::file::rs::RsFile;
use crate::file::ts::TsFile;
use crate::file_tree::FileTree;

/// A service file below `util/ajax/api` and its handler file below `router/api`.
pub(crate) struct AjaxPair<'a> {
    pub(crate) ts_path: &'a Path,
    pub(crate) ts_source: &'a str,
    pub(crate) ts: &'a TsFile,
    pub(crate) rs_path: PathBuf,
    pub(crate) rs: &'a RsFile,
    /// The parts of the path of the handler file after `router/api`, without the extension.
    pub(crate) handler_parts: Vec<String>,
}

/// The handler file has the path of the service file, or the path of a folder that the service file is in. A service
/// file with no handler file is not in the list: `ajax-tree` reports it.
pub(crate) fn ajax_pairs<'a>(files: &'a FileTree, srcs: &[PathBuf]) -> Vec<AjaxPair<'a>> {
    let routers: Vec<PathBuf> = srcs.iter().map(|src| without_dot(src).join("router").join("api")).filter(|router| files.has_dir(router)).collect();
    let mut pairs = Vec::new();
    for src in srcs {
        let api = without_dot(src).join("util").join("ajax").join("api");
        for path in files.files_below(&api) {
            let Some(File::Ts { source, ts }) = files.get(path) else {
                continue;
            };
            let Ok(relative) = path.strip_prefix(&api) else {
                continue;
            };
            if !file_name(path).ends_with(".ts") {
                continue;
            }
            let handler = relative.ancestors().find_map(|place| {
                routers.iter().find_map(|router| {
                    let rs_path = router.join(place.with_extension("rs"));
                    if files.has_dir(&router.join(place.with_extension(""))) {
                        return None;
                    }
                    let File::Rs { rs, .. } = files.get(&rs_path)? else {
                        return None;
                    };
                    Some((place.with_extension(""), rs_path, rs))
                })
            });
            if let Some((place, rs_path, rs)) = handler {
                pairs.push(AjaxPair {
                    ts_path: path,
                    ts_source: source,
                    ts,
                    rs_path,
                    rs,
                    handler_parts: place.components().filter_map(|part| part.as_os_str().to_str().map(str::to_owned)).collect(),
                });
            }
        }
    }
    pairs
}
