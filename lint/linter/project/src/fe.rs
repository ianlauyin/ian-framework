pub mod component_folder;
pub mod component_root_tag;
pub mod css_import;
pub mod json_camel_case;
pub mod log_secret_param;
pub mod module_folder;
pub mod page_import;
pub mod router_folder;

#[cfg(test)]
pub(crate) mod tests {
    use std::path::{Path, PathBuf};

    use ian_lint_core::file::File;
    use ian_lint_core::file::css::CssFile;
    use ian_lint_core::file::rs::RsFile;
    use ian_lint_core::file::ts::TsFile;
    use ian_lint_core::file_tree::FileTree;

    /// A tree of `.ts`, `.tsx`, `.css` and `.rs` files. Each file has the given source.
    pub(crate) fn tree_of(files: &[(&str, &str)]) -> FileTree {
        let files = files.iter().map(|(path, source)| {
            let path = PathBuf::from(path);
            let source = (*source).to_owned();
            let file = if path.extension().is_some_and(|extension| extension == "rs") {
                let rs = RsFile::parse(&source).unwrap();
                File::Rs { source, rs }
            } else if path.extension().is_some_and(|extension| extension == "css") {
                let css = CssFile::parse(&source).unwrap();
                File::Css { source, css }
            } else {
                let ts = TsFile::parse(Path::new(&path), &source).unwrap();
                File::Ts { ts: Box::new(ts) }
            };
            (path, file.into())
        });
        FileTree { files: files.collect() }
    }

    /// A tree of empty files.
    pub(crate) fn tree(paths: &[&str]) -> FileTree {
        let files: Vec<_> = paths.iter().map(|path| (*path, "")).collect();
        tree_of(&files)
    }
}
