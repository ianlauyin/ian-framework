use crate::exception;
use crate::exception::Exception;

pub const REDIS_COMMAND_FAILED: &str = "REDIS_COMMAND_FAILED";
pub const REDIS_UNREACHABLE: &str = "REDIS_UNREACHABLE";
pub const REDIS_URL_INVALID: &str = "REDIS_URL_INVALID";
pub const REDIS_VALUE_INVALID: &str = "REDIS_VALUE_INVALID";

pub(crate) fn url_invalid(err: redis::RedisError) -> Exception {
    exception!(
        code = REDIS_URL_INVALID,
        "redis url is not valid",
        source = err
    )
}

pub(crate) fn command_failed(err: redis::RedisError) -> Exception {
    exception!(
        code = REDIS_COMMAND_FAILED,
        "redis command failed",
        source = err
    )
}

pub(crate) fn value_invalid(err: serde_json::Error) -> Exception {
    exception!(
        code = REDIS_VALUE_INVALID,
        "redis value is not valid",
        source = err
    )
}

pub(crate) fn unreachable(err: redis::RedisError) -> Exception {
    exception!(code = REDIS_UNREACHABLE, "cannot reach redis", source = err)
}
