pub mod rs;

use ian_lint_core::lint::rule::Rules;
use ian_lint_shared_rule::rs::cfg_on_mod;
use ian_lint_shared_rule::rs::exception_code;
use ian_lint_shared_rule::rs::import_group_order;
use ian_lint_shared_rule::rs::no_import_alias;
use ian_lint_shared_rule::rs::no_serde_flatten_skip;
use ian_lint_shared_rule::rs::result_type;
use ian_lint_shared_rule::rs::test_mod_name_and_place;
use ian_lint_shared_rule::rs::type_impl_group;
use ian_lint_shared_rule::rs_structure::nested_crate;
use ian_lint_shared_rule::rs_structure::plain_serde_type;

/// The shared rules that this linter uses, and its own rules.
pub const RULES: Rules = Rules {
    project_structure: &[],
    fe_structure: &[],
    rs_structure: &[nested_crate::diagnose, plain_serde_type::diagnose],
    image: &[],
    css: &[],
    rs: &[
        cfg_on_mod::diagnose,
        exception_code::diagnose,
        import_group_order::diagnose,
        no_import_alias::diagnose,
        no_serde_flatten_skip::diagnose,
        result_type::diagnose,
        test_mod_name_and_place::diagnose,
        type_impl_group::diagnose,
        rs::env_access::diagnose,
        rs::no_panic::diagnose,
    ],
    ts: &[],
};
