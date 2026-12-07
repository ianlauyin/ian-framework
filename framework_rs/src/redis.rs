mod client;
mod error;
mod macros;
mod ops;
mod script;

pub use redis::ConnectionInfo;
pub use redis::aio::{ConnectionManager, ConnectionManagerConfig};

pub use client::{Redis, parse_url};
pub use error::{REDIS_COMMAND_FAILED, REDIS_UNREACHABLE, REDIS_URL_INVALID, REDIS_VALUE_INVALID};
pub use script::{Script, script};

pub(crate) use ops::with_redis_log;

pub use crate::{
    redis_add as add, redis_contains as contains, redis_delete as delete, redis_get as get,
    redis_members as members, redis_remove as remove, redis_set as set,
};

#[doc(hidden)]
pub mod __private {
    pub use super::ops::{add, contains, delete, get, members, remove, set};
}
