//! The linter of the frontend package of the framework.

pub mod ts;

use ian_lint_core::lint::rule::Rules;

/// The rules that this linter adds to the shared rules.
pub const RULES: Rules = Rules {
    project_structure: &[],
    fe_structure: &[],
    rs_structure: &[],
    image: &[],
    css: &[],
    rs: &[],
    ts: &[ts::const_name::diagnose, ts::file_name::diagnose, ts::function_form::diagnose],
};
