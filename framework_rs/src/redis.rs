mod client;
mod error;
mod macros;
mod ops;
mod script;

pub use redis::ConnectionInfo;
pub use redis::aio::ConnectionManager;
pub use redis::aio::ConnectionManagerConfig;

pub use client::Redis;
pub use client::parse_url;
pub use error::REDIS_COMMAND_FAILED;
pub use error::REDIS_UNREACHABLE;
pub use error::REDIS_URL_INVALID;
pub use error::REDIS_VALUE_INVALID;
pub use script::Script;
pub use script::script;

pub(crate) use ops::with_redis_log;

pub use crate::redis_add as add;
pub use crate::redis_contains as contains;
pub use crate::redis_delete as delete;
pub use crate::redis_get as get;
pub use crate::redis_members as members;
pub use crate::redis_remove as remove;
pub use crate::redis_set as set;

#[doc(hidden)]
pub mod __private {
    pub use super::ops::add;
    pub use super::ops::contains;
    pub use super::ops::delete;
    pub use super::ops::get;
    pub use super::ops::members;
    pub use super::ops::remove;
    pub use super::ops::set;
}
