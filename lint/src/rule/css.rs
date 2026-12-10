pub mod class_prefix;
pub mod empty_line_before;
pub mod selector_nested_pattern;
pub mod single_root;

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::css::CssFile;

/// A rule gets each `.css` file of the frontend, with the src folders of the frontend.
pub type Diagnose = fn(&Path, &CssFile, &[PathBuf]) -> Vec<Diagnostic>;

pub const FRAMEWORK_RULES: [Diagnose; 2] = [
    empty_line_before::diagnose,
    selector_nested_pattern::diagnose,
];

pub const PROJECT_RULES: [Diagnose; 4] = [
    empty_line_before::diagnose,
    selector_nested_pattern::diagnose,
    single_root::diagnose,
    class_prefix::diagnose,
];
