#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::tests_outside_test_module,
    reason = "An integration test file is a test module."
)]

mod api_type_import;
mod config_access;
mod job_folder;
mod no_comment;
mod no_panic;
mod ops_import;
mod router_function_first;
pub(crate) mod support;
