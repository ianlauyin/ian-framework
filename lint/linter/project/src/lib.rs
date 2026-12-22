//! The linter of a project: a frontend package or a backend crate that uses the framework.

pub mod cross;
pub mod css;
pub mod folder;
pub mod rs;
pub mod ts;

use std::path::{Path, PathBuf};

use ian_lint_core::file_tree::FileTree;
use ian_lint_core::lint::check_code_style;
use ian_lint_core::lint::rule::Rules;
use ian_lint_core::shared_rules::{asset, css as shared_css, folder as shared_folder, rs as shared_rs, ts as shared_ts};
use ian_lint_core::tool::LinterResult;

/// The folder of the frontend package and the folder of the backend crate. The two folders have the same parent.
const FRONTEND: &str = "frontend";
const BACKEND: &str = "backend";

pub const RULES: Rules = Rules {
    folder: &[
        shared_folder::test_location::diagnose,
        folder::component_folder::diagnose,
        folder::component_root_tag::diagnose,
        folder::css_import::diagnose,
        folder::json_camel_case::diagnose,
        folder::log_secret_param::diagnose,
        folder::module_folder::diagnose,
        folder::page_import::diagnose,
        folder::router_folder::diagnose,
    ],
    asset: &[asset::image_bytes::diagnose],
    css: &[
        shared_css::nested_selector::diagnose,
        shared_css::no_comment::diagnose,
        css::global_prefix::diagnose,
        css::page_css::diagnose,
        css::single_root_selector::diagnose,
    ],
    rs: &[
        shared_rs::cfg_on_mod::diagnose,
        shared_rs::config_import::diagnose,
        shared_rs::env_name::diagnose,
        shared_rs::exception_code::diagnose,
        shared_rs::impl_order::diagnose,
        shared_rs::import_order::diagnose,
        shared_rs::inherent_impl::diagnose,
        shared_rs::no_comment::diagnose,
        shared_rs::no_framework_alias::diagnose,
        shared_rs::no_panic::diagnose,
        shared_rs::ops_import::diagnose,
        shared_rs::private_static::diagnose,
        shared_rs::result_type::diagnose,
        shared_rs::single_import::diagnose,
        shared_rs::std_env::diagnose,
        shared_rs::test_mod::diagnose,
        rs::exception_message::diagnose,
        rs::json_camel_case::diagnose,
    ],
    ts: &[
        shared_ts::all_static_class_private_helper::diagnose,
        shared_ts::const_name::diagnose,
        shared_ts::declaration_order::diagnose,
        shared_ts::effect_explicit_dependencies::diagnose,
        shared_ts::function_in_object::diagnose,
        shared_ts::image_import_name::diagnose,
        shared_ts::no_comment::diagnose,
        shared_ts::no_import_meta_glob::diagnose,
        shared_ts::override_method_order::diagnose,
        shared_ts::private_method_last::diagnose,
        shared_ts::round_scale::diagnose,
        shared_ts::single_method_class::diagnose,
        shared_ts::type_assertion::diagnose,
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

const CROSS_RULES: [cross::Diagnose; 6] = [
    cross::ajax_handler::diagnose,
    cross::ajax_path::diagnose,
    cross::ajax_tree::diagnose,
    cross::ajax_type::diagnose,
    cross::ajax_view_tree::diagnose,
    cross::error_message_sync::diagnose,
];

/// Checks the package or the crate at the root. When the other side of the project is next to the root, it also
/// checks the two sides against each other.
pub fn check(root: &Path, mut files: FileTree) -> LinterResult {
    let mut diagnostics = check_code_style(&files, &RULES);
    let is_frontend = root.join("package.json").is_file();
    let other_side = root.join("..").join(if is_frontend { BACKEND } else { FRONTEND });
    if other_side.is_dir() {
        let other_src = Path::new("..").join(if is_frontend { BACKEND } else { FRONTEND }).join("src");
        let srcs = if is_frontend { [PathBuf::from("src"), other_src] } else { [other_src, PathBuf::from("src")] };
        files.files.extend(FileTree::walk(root, &other_side)?.files);
        for diagnose in CROSS_RULES {
            diagnostics.extend(diagnose(&files, &srcs));
        }
    }
    Ok(diagnostics)
}
