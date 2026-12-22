//! The rules for the two sides of a project: each one checks the frontend package against the backend crate.

pub mod ajax_handler;
pub(crate) mod ajax_pair;
pub mod ajax_path;
pub mod ajax_tree;
pub mod ajax_type;
pub mod ajax_view_tree;
pub mod error_message_sync;

use std::path::PathBuf;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file_tree::FileTree;

/// The arguments are the files of the two sides and the two `src` folders: the frontend one, then the backend one.
pub type Diagnose = fn(&FileTree, &[PathBuf]) -> Vec<Diagnostic>;
