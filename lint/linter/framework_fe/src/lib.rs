//! The linter of the frontend package of the framework.

use std::path::Path;

use ian_lint_core::file_tree::FileTree;
use ian_lint_core::lint::check_code_style;
use ian_lint_core::lint::rule::Rules;
use ian_lint_core::shared_rules::{asset, css, folder, ts};
use ian_lint_core::tool::LinterResult;

pub const RULES: Rules = Rules {
    folder: &[folder::test_location::diagnose],
    asset: &[asset::image_bytes::diagnose],
    css: &[css::nested_selector::diagnose, css::no_comment::diagnose],
    rs: &[],
    ts: &[
        ts::all_static_class_private_helper::diagnose,
        ts::const_name::diagnose,
        ts::declaration_order::diagnose,
        ts::effect_explicit_dependencies::diagnose,
        ts::file_name::diagnose,
        ts::function_form::diagnose,
        ts::function_in_object::diagnose,
        ts::image_import_name::diagnose,
        ts::no_comment::diagnose,
        ts::no_import_meta_glob::diagnose,
        ts::override_method_order::diagnose,
        ts::private_method_last::diagnose,
        ts::round_scale::diagnose,
        ts::single_method_class::diagnose,
        ts::type_assertion::diagnose,
    ],
};

#[expect(clippy::needless_pass_by_value, reason = "The signature is the `Check` type of the core: the project linter adds files to the tree.")]
pub fn check(_root: &Path, files: FileTree) -> LinterResult {
    Ok(check_code_style(&files, &RULES))
}
