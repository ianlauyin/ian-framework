#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::tests_outside_test_module,
    reason = "An integration test file is a test module."
)]

mod all_static_class_private_helper;
mod class_method_order;
mod component_signature;
mod function_in_object;
mod image_import_name;
mod no_assigned_function;
mod no_import_meta_glob;
mod single_method_class;
pub(crate) mod support;
mod type_assertion;
