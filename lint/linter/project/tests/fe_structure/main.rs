#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::tests_outside_test_module,
    reason = "An integration test file is a test module."
)]

mod log_usage;
mod no_lone_index;
mod no_undeclared_custom_property;
mod root_tag_sync;
pub(crate) mod support;
mod unique_page_name;
