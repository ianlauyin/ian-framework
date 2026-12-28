#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::tests_outside_test_module,
    reason = "An integration test file is a test module."
)]

mod nested_selector;
mod root_selector_name;
mod single_root_selector;
pub(crate) mod support;
