use redis::aio::ConnectionManager;
pub use redis::aio::ConnectionManagerConfig;

use crate::exception;
use crate::exception::Exception;

pub const REDIS_UNREACHABLE: &str = "REDIS_UNREACHABLE";
pub const REDIS_URL_INVALID: &str = "REDIS_URL_INVALID";

pub async fn connect(
    url: &str,
    config: ConnectionManagerConfig,
) -> Result<ConnectionManager, Exception> {
    let client = redis::Client::open(url).map_err(|err| {
        exception!(
            code = REDIS_URL_INVALID,
            "redis url is not valid",
            source = err
        )
    })?;
    let mut conn = ConnectionManager::new_with_config(client, config)
        .await
        .map_err(unreachable)?;
    let pong: String = redis::cmd("PING")
        .query_async(&mut conn)
        .await
        .map_err(unreachable)?;
    if pong != "PONG" {
        return Err(exception!(code = REDIS_UNREACHABLE, "cannot reach redis"));
    }
    Ok(conn)
}

fn unreachable(err: redis::RedisError) -> Exception {
    exception!(code = REDIS_UNREACHABLE, "cannot reach redis", source = err)
}
