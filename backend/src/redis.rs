mod client;
mod error;
mod macros;
mod ops;
mod script;

pub use redis::ConnectionInfo;
pub use redis::aio::ConnectionManager;
pub use redis::aio::ConnectionManagerConfig;

pub use client::RedisClient;
pub use client::parse_redis_url;
pub use error::REDIS_COMMAND_FAILED;
pub use error::REDIS_UNREACHABLE;
pub use error::REDIS_URL_INVALID;
pub use error::REDIS_VALUE_INVALID;
pub use script::RedisScript;
pub use script::redis_script;

pub(crate) use ops::with_redis_log;

pub use crate::redis_delete as delete;
pub use crate::redis_get as get;
pub use crate::redis_set as set;
pub use crate::redis_set_add as set_add;
pub use crate::redis_set_contains as set_contains;
pub use crate::redis_set_members as set_members;
pub use crate::redis_set_remove as set_remove;

#[doc(hidden)]
pub mod __private {
    pub use super::ops::delete;
    pub use super::ops::get;
    pub use super::ops::set;
    pub use super::ops::set_add;
    pub use super::ops::set_contains;
    pub use super::ops::set_members;
    pub use super::ops::set_remove;
}
