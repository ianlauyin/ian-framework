use redis::ConnectionInfo;
use redis::IntoConnectionInfo as _;
use redis::aio::ConnectionManager;
use redis::aio::ConnectionManagerConfig;

use super::error::to_exception;
use super::ops::with_redis_log;
use crate::app_error::AppError;

#[derive(Clone)]
pub struct RedisClient {
    conn: ConnectionManager,
}

impl RedisClient {
    pub async fn connect(url: &str, config: ConnectionManagerConfig) -> Result<Self, AppError> {
        Self::connect_with_info(parse_redis_url(url)?, config).await
    }

    pub async fn connect_with_info(
        info: ConnectionInfo,
        config: ConnectionManagerConfig,
    ) -> Result<Self, AppError> {
        with_redis_log("Redis/connect", async {
            let client = redis::Client::open(info)
                .map_err(|err| to_exception("open redis client failed", err))?;
            let conn = ConnectionManager::new_with_config(client, config)
                .await
                .map_err(|err| to_exception("connect to redis failed", err))?;
            Ok(Self { conn })
        })
        .await
    }

    pub const fn from_manager(conn: ConnectionManager) -> Self {
        Self { conn }
    }

    pub(crate) fn conn(&self) -> ConnectionManager {
        self.conn.clone()
    }
}

pub fn parse_redis_url(url: &str) -> Result<ConnectionInfo, AppError> {
    url.into_connection_info()
        .map_err(|err| to_exception("redis url is not valid", err))
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::redis::REDIS_URL_INVALID;

    #[test]
    fn a_tls_url_is_accepted() {
        parse_redis_url("rediss://default:secret@redis.example.com:6379").unwrap();
    }

    #[test]
    fn a_url_that_is_not_redis_is_refused() {
        let err = parse_redis_url("postgres://default:secret@example.com").unwrap_err();
        assert_eq!(err.code(), REDIS_URL_INVALID);
        assert!(!err.to_string().contains("secret"));
    }
}
