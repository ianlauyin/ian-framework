use std::path::{Path, PathBuf};

use crate::file::ParsedSourceFile;
use crate::file::place::{file_name, strip_current_dir_components};
use crate::file::rs::ParsedRustFile;
use crate::file::ts::ParsedTypeScriptFile;
use crate::file_tree::SourceFileIndex;

/// A service file below `api/services` and its handler file below `router/api`.
pub(crate) struct ApiServiceHandlerPair<'a> {
    pub(crate) ts_path: &'a Path,
    pub(crate) ts_source: &'a str,
    pub(crate) ts: &'a ParsedTypeScriptFile,
    pub(crate) rs_path: PathBuf,
    pub(crate) rs: &'a ParsedRustFile,
    /// The parts of the path of the handler file after `router/api`, without the extension.
    pub(crate) handler_parts: Vec<String>,
}

/// The handler file has the path of the service file, or the path of a folder that the service file is in. A service
/// file with no handler file is not in the list: `api-service-router-tree-match` reports it.
pub(crate) fn ajax_pairs<'a>(files: &'a SourceFileIndex, srcs: &[PathBuf]) -> Vec<ApiServiceHandlerPair<'a>> {
    let routers: Vec<PathBuf> = srcs
        .iter()
        .map(|src| strip_current_dir_components(src).join("router").join("api"))
        .filter(|router| files.has_indexed_files_below(router))
        .collect();
    let mut pairs = Vec::new();
    for src in srcs {
        let api = strip_current_dir_components(src).join("api").join("services");
        for path in files.files_below(&api) {
            let Some(ParsedSourceFile::Ts { source, ts }) = files.get(path) else {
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
                    if files.has_indexed_files_below(&router.join(place.with_extension(""))) {
                        return None;
                    }
                    let ParsedSourceFile::Rs { rs, .. } = files.get(&rs_path)? else {
                        return None;
                    };
                    Some((place.with_extension(""), rs_path, rs))
                })
            });
            if let Some((place, rs_path, rs)) = handler {
                pairs.push(ApiServiceHandlerPair {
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
