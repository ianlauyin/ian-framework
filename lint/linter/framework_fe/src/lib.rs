//! The linter of the frontend package of the framework.

pub mod ts;

use ian_lint_core::lint::rule::Rules;

/// The rules that this linter adds to the shared rules.
pub const RULES: Rules = Rules {
    fe: &[],
    asset: &[],
    css: &[],
    rs: &[],
    ts: &[ts::file_name::diagnose, ts::function_form::diagnose],
};
