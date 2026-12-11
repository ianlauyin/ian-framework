pub mod global_prefix;
pub mod nested_selector;
pub mod single_root_selector;

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::css::CssFile;

/// A rule gets each `.css` file of the frontend, with the src folders of the frontend.
pub type Diagnose = fn(&Path, &CssFile, &[PathBuf]) -> Vec<Diagnostic>;

pub const FRAMEWORK_RULES: [Diagnose; 1] = [nested_selector::diagnose];

pub const PROJECT_RULES: [Diagnose; 3] = [single_root_selector::diagnose, global_prefix::diagnose, nested_selector::diagnose];
