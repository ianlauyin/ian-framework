use std::path::Path;
use std::path::PathBuf;

use ian_lint_core::file::File;
use ian_lint_core::file::path::PathExt as _;
use ian_lint_core::file::rs::RsFile;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::file_tree::FileTree;

/// A service file below `util/ajax/api` and its handler file below `router/api`.
pub(crate) struct AjaxPair<'a> {
    pub(crate) ts_path: &'a Path,
    pub(crate) ts: &'a TsFile,
    pub(crate) rs_path: PathBuf,
    pub(crate) rs: &'a RsFile,
    /// The parts of the path of the handler file after `router/api`, without the extension.
    pub(crate) handler_parts: Vec<String>,
}

/// The handler file has the path of the service file, or the path of a folder that the service file is in. A service
/// file with no handler file is not in the list: `ajax-tree` reports it.
pub(crate) fn ajax_pairs<'a>(files: &'a FileTree, srcs: &[PathBuf]) -> Vec<AjaxPair<'a>> {
    let routers: Vec<PathBuf> = srcs.iter().map(|src| src.join("router/api")).filter(|router| has_source(files, router)).collect();
    let mut pairs = Vec::new();
    for src in srcs {
        let api = src.join("util/ajax/api");
        for path in files.files_below(&api) {
            let Some(File::Ts { ts }) = files.get(path) else { continue };
            let Ok(relative) = path.strip_prefix(&api) else { continue };
            if !is_source(path) || !path.name().is_some_and(|name| name.ends_with(".ts")) {
                continue;
            }
            let handler = relative.ancestors().find_map(|place| {
                routers.iter().find_map(|router| {
                    let rs_path = router.join(place.with_extension("rs"));
                    // A file with a folder of the same name adjacent to it is a module file.
                    if has_source(files, &router.join(place.with_extension(""))) {
                        return None;
                    }
                    let File::Rs { rs, .. } = files.get(&rs_path)? else { return None };
                    Some((place.with_extension(""), rs_path, rs))
                })
            });
            if let Some((place, rs_path, rs)) = handler {
                pairs.push(AjaxPair {
                    ts_path: path,
                    ts,
                    rs_path,
                    rs,
                    handler_parts: place.iter().filter_map(|part| part.to_str().map(str::to_owned)).collect(),
                });
            }
        }
    }
    pairs
}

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

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::path::PathBuf;

    use ian_lint_core::file::File;

    use super::ajax_pairs;

    use crate::tests::tree;

    fn pairs(paths: &[&str], others: &[&str], srcs: &[&str]) -> Vec<(String, String, Vec<String>)> {
        let mut files = tree(paths);
        for other in others {
            files.files.insert(Path::new(other).to_path_buf(), File::Other.into());
        }
        let srcs: Vec<PathBuf> = srcs.iter().map(PathBuf::from).collect();
        let pairs = ajax_pairs(&files, &srcs);
        pairs
            .into_iter()
            .map(|pair| (pair.ts_path.display().to_string(), pair.rs_path.display().to_string(), pair.handler_parts))
            .collect()
    }

    #[test]
    fn a_service_file_has_the_handler_file_of_its_path_or_of_its_folder() {
        let paths = [
            "src/util/ajax/api/account/login.ts",
            "src/util/ajax/api/client/policy/list.ts",
            "src/util/ajax/api/team.ts",
            "src/util/ajax/api/Form.tsx",
            "../backend/src/router/api.rs",
            "../backend/src/router/api/account.rs",
            "../backend/src/router/api/account/login.rs",
            "../backend/src/router/api/client.rs",
            "../backend/src/router/api/Form.rs",
        ];
        assert_eq!(
            pairs(&paths, &[], &["src", "../backend/src"]),
            [
                (
                    "src/util/ajax/api/account/login.ts".to_owned(),
                    "../backend/src/router/api/account/login.rs".to_owned(),
                    vec!["account".to_owned(), "login".to_owned()]
                ),
                (
                    "src/util/ajax/api/client/policy/list.ts".to_owned(),
                    "../backend/src/router/api/client.rs".to_owned(),
                    vec!["client".to_owned()]
                ),
            ]
        );
    }

    #[test]
    fn a_file_that_no_rule_reads_is_not_in_a_pair() {
        let paths = ["src/util/ajax/api/client.ts", "src/util/ajax/api/client/global.d.ts", "../backend/src/router/api/client.rs"];
        let others = ["../backend/src/router/api/client/README.md", "src/util/ajax/api/client/README.md"];
        assert_eq!(
            pairs(&paths, &others, &["src", "../backend/src"]),
            [("src/util/ajax/api/client.ts".to_owned(), "../backend/src/router/api/client.rs".to_owned(), vec!["client".to_owned()])]
        );
    }
}
