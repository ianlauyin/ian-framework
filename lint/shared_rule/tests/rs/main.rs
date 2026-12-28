#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::tests_outside_test_module,
    reason = "An integration test file is a test module."
)]

mod cfg_on_mod;
mod exception_code;
mod import_group_order;
mod no_import_alias;
mod no_serde_flatten_skip;
mod result_type;
mod test_mod_name_and_place;
mod type_impl_group;
