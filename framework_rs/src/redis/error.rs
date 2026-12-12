use redis::ErrorKind;
use redis::RedisError;

use crate::exception;
use crate::exception::Exception;

pub const REDIS_COMMAND_FAILED: &str = "REDIS_COMMAND_FAILED";
pub const REDIS_UNREACHABLE: &str = "REDIS_UNREACHABLE";
pub const REDIS_URL_INVALID: &str = "REDIS_URL_INVALID";
pub const REDIS_VALUE_INVALID: &str = "REDIS_VALUE_INVALID";

pub(crate) fn to_exception(message: &'static str, err: RedisError) -> Exception {
    exception!(code = error_code(&err), message, source = err)
}

fn error_code(err: &RedisError) -> &'static str {
    if err.kind() == ErrorKind::InvalidClientConfig {
        return REDIS_URL_INVALID;
    }
    if err.is_io_error()
        || err.is_timeout()
        || err.is_connection_dropped()
        || err.is_connection_refusal()
    {
        return REDIS_UNREACHABLE;
    }
    REDIS_COMMAND_FAILED
}
