//! The linter of a Rust crate of the framework.

pub mod rs;

use ian_lint_core::lint::rule::Rules;

/// The rules that this linter adds to the shared rules.
pub const RULES: Rules = Rules {
    project_structure: &[],
    fe_structure: &[],
    rs_structure: &[],
    image: &[],
    css: &[],
    rs: &[rs::env_access::diagnose, rs::no_panic::diagnose],
    ts: &[],
};
