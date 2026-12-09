use std::path::{Path, PathBuf};

use crate::config::Side;
use crate::diagnostic::Diagnostic;
use crate::file_tree::FileTree;

pub mod fe_ajax_tree;
pub mod fe_component_folder;
pub mod fe_module_folder;
pub mod rs_router_folder;

pub(crate) struct FolderRule {
    pub(crate) side: Side,
    pub(crate) check: fn(&Path, &FileTree, &[PathBuf]) -> Vec<Diagnostic>,
}

impl FolderRule {
    pub(crate) const fn new(
        side: Side,
        check: fn(&Path, &FileTree, &[PathBuf]) -> Vec<Diagnostic>,
    ) -> Self {
        Self { side, check }
    }
}
