//! The linter of a project: a frontend package and a backend crate that use the framework.

pub mod css;
pub mod fe_structure;
pub mod image;
pub mod project_structure;
pub mod rs;
pub mod rs_structure;
pub mod ts;

use ian_lint_core::lint::rule::Rules;

/// The rules that this linter adds to the shared rules.
pub const RULES: Rules = Rules {
    project_structure: &[
        project_structure::ajax_handler::diagnose,
        project_structure::ajax_path::diagnose,
        project_structure::ajax_tree::diagnose,
        project_structure::ajax_type::diagnose,
        project_structure::ajax_view_tree::diagnose,
        project_structure::error_message_sync::diagnose,
    ],
    fe_structure: &[
        fe_structure::component_folder::diagnose,
        fe_structure::component_root_tag::diagnose,
        fe_structure::css_import::diagnose,
        fe_structure::log_secret_param::diagnose,
        fe_structure::module_folder::diagnose,
        fe_structure::page_import::diagnose,
    ],
    rs_structure: &[rs_structure::json_camel_case::diagnose, rs_structure::router_folder::diagnose],
    image: &[image::image_bytes::diagnose],
    css: &[
        css::global_prefix::diagnose,
        css::nested_selector::diagnose,
        css::no_root_is_where::diagnose,
        css::page_css::diagnose,
        css::single_root_selector::diagnose,
    ],
    rs: &[
        rs::config_access::diagnose,
        rs::exception_message::diagnose,
        rs::json_camel_case::diagnose,
        rs::no_comment::diagnose,
        rs::no_panic::diagnose,
        rs::ops_import::diagnose,
    ],
    ts: &[
        ts::ajax_call_place::diagnose,
        ts::ajax_import::diagnose,
        ts::ajax_name::diagnose,
        ts::ajax_no_extends::diagnose,
        ts::capture_action_name::diagnose,
        ts::component_folder::diagnose,
        ts::const_name::diagnose,
        ts::file_name::diagnose,
        ts::function_form::diagnose,
        ts::jsx_prop_read::diagnose,
        ts::layer_import::diagnose,
        ts::module_import::diagnose,
        ts::module_registration::diagnose,
        ts::module_shape::diagnose,
        ts::no_arrow_method::diagnose,
        ts::no_comment::diagnose,
        ts::no_browser_io::diagnose,
        ts::page_action_first::diagnose,
        ts::page_context::diagnose,
    ],
};

#[cfg(test)]
pub(crate) mod tests {
    use std::path::Path;
    use std::path::PathBuf;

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
