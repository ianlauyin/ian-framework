#![allow(
    clippy::assigning_clones,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::missing_assert_message,
    clippy::tests_outside_test_module,
    clippy::unwrap_used,
    reason = "Clippy does not see the test folder of a workspace member, so its exceptions for tests do not apply."
)]
#![allow(clippy::let_underscore_untyped, clippy::shadow_unrelated, reason = "A test ignores many results and uses the same name again for each step.")]

mod app;
#[cfg(feature = "auth")]
mod auth;
mod config;
#[cfg(feature = "db")]
mod db;
mod http;
mod job;
mod logging;
#[cfg(feature = "redis")]
mod redis;
