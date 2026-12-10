pub mod fe_ajax_tree;
pub mod fe_component_folder;
pub mod fe_module_folder;
pub mod fe_page_import;
pub mod rs_router_folder;

use std::path::PathBuf;

use crate::diagnostic::Diagnostic;
use crate::file_tree::FileTree;

/// A rule gets the file tree and the src folders of its side: it examines the paths itself, and it reads and parses
/// the files that it needs.
pub type Diagnose = fn(&FileTree, &[PathBuf]) -> Vec<Diagnostic>;

/// The `framework` ruleset has no folder rule.
pub const PROJECT_FE_RULES: [Diagnose; 3] = [
    fe_component_folder::diagnose,
    fe_module_folder::diagnose,
    fe_page_import::diagnose,
];

pub const PROJECT_BE_RULES: [Diagnose; 1] = [rs_router_folder::diagnose];

/// A rule for the two sides gets the src folders of the two sides.
pub const PROJECT_ALL_RULES: [Diagnose; 1] = [fe_ajax_tree::diagnose];
