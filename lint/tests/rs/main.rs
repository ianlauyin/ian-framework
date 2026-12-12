#![allow(clippy::tests_outside_test_module, reason = "An integration test file is a test module.")]

mod cfg_on_mod;
mod config_import;
mod env_name;
mod exception_code;
mod exception_new;
mod impl_order;
mod import_order;
mod inherent_impl;
mod json_camel_case;
mod no_framework_alias;
mod no_nested_import;
mod no_panic;
mod no_self_import;
mod ops_import;
mod private_static;
mod result_type;
mod std_env;
mod super_path;
pub(crate) mod support;
mod test_crate_path;
mod test_items;
