//! The linter of a Rust crate of the framework.

pub mod rs;

use ian_lint_core::lint::rule::Rules;

/// The rules that this linter adds to the shared rules.
pub const RULES: Rules = Rules {
    fe: &[],
    image: &[],
    css: &[],
    rs: &[rs::env_name::diagnose, rs::std_env::diagnose],
    ts: &[],
};
