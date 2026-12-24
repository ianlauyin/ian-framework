use redis::FromRedisValue;
use redis::ToRedisArgs;

use crate::exception::Exception;

use super::client::Redis;
use super::error::to_exception;
use super::ops::with_redis_log;

#[allow(clippy::struct_field_names, reason = "The field is the `Script` of the `redis` crate.")]
pub struct Script {
    script: redis::Script,
    keys: Vec<Vec<u8>>,
    args: Vec<Vec<u8>>,
}

impl Script {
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

    pub async fn invoke<T: FromRedisValue>(self, redis: &Redis) -> Result<T, Exception> {
        with_redis_log("Redis/script", async move {
            let mut invocation = self.script.prepare_invoke();
            for key in &self.keys {
                invocation.key(key.as_slice());
            }
            for arg in &self.args {
                invocation.arg(arg.as_slice());
            }
            invocation.invoke_async(&mut redis.conn()).await.map_err(|err| to_exception("redis script failed", err))
        })
        .await
    }
}

pub fn script(source: &str) -> Script {
    Script {
        script: redis::Script::new(source),
        keys: Vec::new(),
        args: Vec::new(),
    }
}
