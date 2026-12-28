#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::tests_outside_test_module,
    reason = "An integration test file is a test module."
)]

mod ajax_backend_sync;
mod error_message_sync;
mod shared_type_sync;
pub(crate) mod support;
mod view_sync;
