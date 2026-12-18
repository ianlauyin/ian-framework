use redis::FromRedisValue;
use redis::ToRedisArgs;

use super::client::RedisClient;
use super::error::to_exception;
use super::ops::with_redis_log;
use crate::app_error::AppError;

pub struct RedisScript {
    script: redis::Script,
    keys: Vec<Vec<u8>>,
    args: Vec<Vec<u8>>,
}

impl RedisScript {
    #[must_use]
    pub fn key(mut self, key: &str) -> Self {
        self.keys.push(key.as_bytes().to_vec());
        self
    }

    #[must_use]
    pub fn arg<T: ToRedisArgs>(mut self, value: T) -> Self {
        self.args.extend(value.to_redis_args());
        self
    }

    pub async fn invoke<T: FromRedisValue>(self, redis: &RedisClient) -> Result<T, AppError> {
        with_redis_log("Redis/script", async move {
            let mut invocation = self.script.prepare_invoke();
            for key in &self.keys {
                invocation.key(key.as_slice());
            }
            for arg in &self.args {
                invocation.arg(arg.as_slice());
            }
            invocation
                .invoke_async(&mut redis.conn())
                .await
                .map_err(|err| to_exception("redis script failed", err))
        })
        .await
    }
}

pub fn redis_script(source: &str) -> RedisScript {
    RedisScript {
        script: redis::Script::new(source),
        keys: Vec::new(),
        args: Vec::new(),
    }
}
