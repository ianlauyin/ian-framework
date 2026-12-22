//! The linter of a project: a frontend package or a backend crate that uses the framework.

pub mod cross;
pub mod css;
pub mod fe;
pub mod rs;
pub mod ts;

use ian_lint_core::lint::rule::Rules;

/// The rules that this linter adds to the shared rules.
pub const RULES: Rules = Rules {
    fe: &[
        fe::component_folder::diagnose,
        fe::component_root_tag::diagnose,
        fe::css_import::diagnose,
        fe::json_camel_case::diagnose,
        fe::log_secret_param::diagnose,
        fe::module_folder::diagnose,
        fe::page_import::diagnose,
        fe::router_folder::diagnose,
        cross::diagnose,
    ],
    image: &[],
    css: &[css::global_prefix::diagnose, css::page_css::diagnose, css::single_root_selector::diagnose],
    rs: &[rs::env_name::diagnose, rs::std_env::diagnose, rs::exception_message::diagnose, rs::json_camel_case::diagnose],
    ts: &[
        ts::ajax_call_place::diagnose,
        ts::ajax_import::diagnose,
        ts::ajax_name::diagnose,
        ts::ajax_no_extends::diagnose,
        ts::capture_action_name::diagnose,
        ts::component_folder::diagnose,
        ts::component_signature::diagnose,
        ts::file_name::diagnose,
        ts::function_form::diagnose,
        ts::jsx_prop_read::diagnose,
        ts::layer_import::diagnose,
        ts::module_import::diagnose,
        ts::module_registration::diagnose,
        ts::module_shape::diagnose,
        ts::no_arrow_method::diagnose,
        ts::no_browser_io::diagnose,
        ts::page_action_first::diagnose,
        ts::page_context::diagnose,
    ],
};
