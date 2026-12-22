use std::path::Path;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::shared_rules::ts::function_form;

/// `module-shape` and `page-context` make the initial state a `const` function with one of these names.
const PERMITTED: [&str; 2] = ["initialState", "initialStore"];

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    function_form::diagnose_with(path, file, &PERMITTED)
}
