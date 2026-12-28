pub mod ts;

use ian_lint_core::lint::rule::Rules;
use ian_lint_shared_rule::fe_structure::nested_package;
use ian_lint_shared_rule::fe_structure::test_location;
use ian_lint_shared_rule::ts::all_static_class_private_helper;
use ian_lint_shared_rule::ts::class_method_order;
use ian_lint_shared_rule::ts::component_signature;
use ian_lint_shared_rule::ts::function_in_object;
use ian_lint_shared_rule::ts::image_import_name;
use ian_lint_shared_rule::ts::no_assigned_function;
use ian_lint_shared_rule::ts::no_import_meta_glob;
use ian_lint_shared_rule::ts::single_method_class;
use ian_lint_shared_rule::ts::type_assertion;

/// The shared rules that this linter uses, and its own rules.
pub const RULES: Rules = Rules {
    project_structure: &[],
    fe_structure: &[nested_package::diagnose, test_location::diagnose],
    rs_structure: &[],
    image: &[],
    css: &[],
    rs: &[],
    ts: &[
        all_static_class_private_helper::diagnose,
        class_method_order::diagnose,
        component_signature::diagnose,
        function_in_object::diagnose,
        image_import_name::diagnose,
        no_assigned_function::diagnose,
        no_import_meta_glob::diagnose,
        single_method_class::diagnose,
        type_assertion::diagnose,
        ts::file_name::diagnose,
        ts::top_level_name_case::diagnose,
    ],
};
