pub mod css;
pub mod fe_structure;
pub mod image;
pub mod project_structure;
pub mod rs;
pub mod rs_structure;
pub mod ts;

use ian_lint_core::lint::rule::Rules;
use ian_lint_shared_rule::fe_structure::nested_package;
use ian_lint_shared_rule::fe_structure::test_location;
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
    project_structure: &[
        project_structure::ajax_backend_sync::diagnose,
        project_structure::error_message_sync::diagnose,
        project_structure::shared_type_sync::diagnose,
        project_structure::view_sync::diagnose,
    ],
    fe_structure: &[
        nested_package::diagnose,
        test_location::diagnose,
        fe_structure::log_usage::diagnose,
        fe_structure::no_lone_index::diagnose,
        fe_structure::no_undeclared_custom_property::diagnose,
        fe_structure::root_tag_sync::diagnose,
        fe_structure::unique_page_name::diagnose,
    ],
    rs_structure: &[
        nested_crate::diagnose,
        plain_serde_type::diagnose,
        rs_structure::exception_message::diagnose,
        rs_structure::json_camel_case::diagnose,
        rs_structure::router_folder::diagnose,
    ],
    image: &[image::image_bytes::diagnose],
    css: &[css::nested_selector::diagnose, css::root_selector_name::diagnose, css::single_root_selector::diagnose],
    rs: &[
        cfg_on_mod::diagnose,
        exception_code::diagnose,
        import_group_order::diagnose,
        no_import_alias::diagnose,
        no_serde_flatten_skip::diagnose,
        result_type::diagnose,
        test_mod_name_and_place::diagnose,
        type_impl_group::diagnose,
        rs::config_access::diagnose,
        rs::job_folder::diagnose,
        rs::no_comment::diagnose,
        rs::no_panic::diagnose,
        rs::ops_import::diagnose,
        rs::router_function_first::diagnose,
    ],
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
        ts::ajax_folder::diagnose,
        ts::ajax_import::diagnose,
        ts::component_props::diagnose,
        ts::file_name::diagnose,
        ts::framework_import::diagnose,
        ts::import_boundary::diagnose,
        ts::jsx_prop_read::diagnose,
        ts::module_definition::diagnose,
        ts::module_registration::diagnose,
        ts::no_comment::diagnose,
        ts::no_direct_browser_io::diagnose,
        ts::page_action_read::diagnose,
        ts::page_context::diagnose,
        ts::page_main_folder::diagnose,
        ts::relative_import::diagnose,
        ts::solid_import::diagnose,
        ts::top_level_name_case::diagnose,
        ts::unrelated_page_import::diagnose,
    ],
};
