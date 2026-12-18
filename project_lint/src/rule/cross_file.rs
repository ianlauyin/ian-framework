pub mod api_error_message_translation_match;
pub mod api_request_response_type_match;
pub mod api_route_path_and_method_match;
pub mod api_router_feature_layout;
pub mod api_service_handler_match;
pub(crate) mod api_service_handler_pair;
pub mod api_service_router_tree_match;
pub mod api_view_type_tree_match;
pub mod component_folder_layout;
pub mod component_stylesheet_import;
pub mod no_sibling_page_import;
pub mod rs_json_camel_case;
pub mod state_module_folder_layout;

use std::path::PathBuf;

use crate::diagnostic::Diagnostic;
use crate::file_tree::SourceFileIndex;

/// A rule gets the file tree and the src folders of its side: it examines the paths itself, and it reads and parses
/// the files that it needs.
pub type CrossFileRule = fn(&SourceFileIndex, &[PathBuf]) -> Vec<Diagnostic>;

/// The two rulesets run the same folder rules.
pub const FRONTEND_RULES: [CrossFileRule; 4] = [
    component_folder_layout::diagnose,
    state_module_folder_layout::diagnose,
    no_sibling_page_import::diagnose,
    component_stylesheet_import::diagnose,
];

pub const BACKEND_RULES: [CrossFileRule; 2] = [api_router_feature_layout::diagnose, rs_json_camel_case::diagnose];

/// A rule for the two sides gets the src folders of the two sides.
pub const CROSS_STACK_RULES: [CrossFileRule; 6] = [
    api_service_router_tree_match::diagnose,
    api_service_handler_match::diagnose,
    api_route_path_and_method_match::diagnose,
    api_request_response_type_match::diagnose,
    api_view_type_tree_match::diagnose,
    api_error_message_translation_match::diagnose,
];

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::path::{Path, PathBuf};

    use crate::file::ParsedSourceFile;
    use crate::file::css::CssFile;
    use crate::file::rs::ParsedRustFile;
    use crate::file::ts::ParsedTypeScriptFile;

    /// A tree of `.ts`, `.tsx`, `.css` and `.rs` files. Each file has the given source.
    pub(crate) fn tree_of(files: &[(&str, &str)]) -> SourceFileIndex {
        let files = files.iter().map(|(path, source)| {
            let path = PathBuf::from(path);
            let source = (*source).to_owned();
            let file = if path.extension().is_some_and(|extension| extension == "rs") {
                let rs = ParsedRustFile::parse(&source).unwrap();
                ParsedSourceFile::Rs { source, rs }
            } else if path.extension().is_some_and(|extension| extension == "css") {
                let css = CssFile::parse(&source).unwrap();
                ParsedSourceFile::Css { source, css }
            } else {
                let ts = ParsedTypeScriptFile::parse(Path::new(&path), &source).unwrap();
                ParsedSourceFile::Ts { source, ts }
            };
            (path, file)
        });
        SourceFileIndex { files: files.collect() }
    }

    /// A tree of empty files.
    pub(crate) fn tree(paths: &[&str]) -> SourceFileIndex {
        let files: Vec<_> = paths.iter().map(|path| (*path, "")).collect();
        tree_of(&files)
    }
}
