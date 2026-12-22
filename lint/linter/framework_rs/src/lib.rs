//! The linter of a Rust crate of the framework.

use std::path::Path;

use ian_lint_core::file_tree::FileTree;
use ian_lint_core::lint::check_code_style;
use ian_lint_core::lint::rule::Rules;
use ian_lint_core::shared_rules::rs;
use ian_lint_core::tool::LinterResult;

pub const RULES: Rules = Rules {
    folder: &[],
    asset: &[],
    css: &[],
    rs: &[
        rs::cfg_on_mod::diagnose,
        rs::config_import::diagnose,
        rs::env_name::diagnose_framework,
        rs::exception_code::diagnose,
        rs::impl_order::diagnose,
        rs::import_order::diagnose,
        rs::inherent_impl::diagnose,
        rs::no_comment::diagnose,
        rs::no_framework_alias::diagnose,
        rs::no_panic::diagnose,
        rs::ops_import::diagnose,
        rs::private_static::diagnose,
        rs::result_type::diagnose,
        rs::single_import::diagnose,
        rs::std_env::diagnose_framework,
        rs::test_mod::diagnose,
    ],
    ts: &[],
};

#[expect(clippy::needless_pass_by_value, reason = "The signature is the `Check` type of the core: the project linter adds files to the tree.")]
pub fn check(_root: &Path, files: FileTree) -> LinterResult {
    Ok(check_code_style(&files, &RULES))
}
