use std::time::Duration;
use std::time::Instant;

use redis::FromRedisValue;
use serde::Serialize;
use serde::de::DeserializeOwned;

use super::client::Redis;
use super::error::REDIS_VALUE_INVALID;
use super::error::to_exception;
use crate::exception;
use crate::exception::Exception;
use crate::logging::request_scope::OpKind;
use crate::logging::request_scope::record_op;

const REDIS_SLOW: Duration = Duration::from_millis(100);

pub async fn get<T: DeserializeOwned>(redis: &Redis, key: &str) -> Result<Option<T>, Exception> {
    with_redis_log("Redis/get", async {
        let raw: Option<Vec<u8>> = query(redis, redis::cmd("GET").arg(key)).await?;
        raw.map(|raw| decode(&raw)).transpose()
    })
    .await
}

pub async fn set<T: Serialize + ?Sized>(
    redis: &Redis,
    key: &str,
    value: &T,
    ttl: Option<Duration>,
) -> Result<(), Exception> {
    with_redis_log("Redis/set", async {
        let mut cmd = redis::cmd("SET");
        cmd.arg(key).arg(encode(value)?);
        if let Some(ttl) = ttl {
            cmd.arg("PX")
                .arg(u64::try_from(ttl.as_millis()).unwrap_or(u64::MAX));
        }
        query(redis, &cmd).await
    })
    .await
}

pub async fn delete(redis: &Redis, key: &str) -> Result<bool, Exception> {
    with_redis_log("Redis/delete", async {
        query(redis, redis::cmd("DEL").arg(key)).await
    })
    .await
}

pub async fn add<T: Serialize + ?Sized>(
    redis: &Redis,
    key: &str,
    member: &T,
) -> Result<bool, Exception> {
    with_redis_log("Redis/add", async {
        query(redis, redis::cmd("SADD").arg(key).arg(encode(member)?)).await
    })
    .await
}

pub async fn remove<T: Serialize + ?Sized>(
    redis: &Redis,
    key: &str,
    member: &T,
) -> Result<bool, Exception> {
    with_redis_log("Redis/remove", async {
        query(redis, redis::cmd("SREM").arg(key).arg(encode(member)?)).await
    })
    .await
}

pub async fn members<T: DeserializeOwned>(redis: &Redis, key: &str) -> Result<Vec<T>, Exception> {
    with_redis_log("Redis/members", async {
        let raw: Vec<Vec<u8>> = query(redis, redis::cmd("SMEMBERS").arg(key)).await?;
        raw.iter().map(|raw| decode(raw)).collect()
    })
    .await
}

pub async fn contains<T: Serialize + ?Sized>(
    redis: &Redis,
    key: &str,
    member: &T,
) -> Result<bool, Exception> {
    with_redis_log("Redis/contains", async {
        query(redis, redis::cmd("SISMEMBER").arg(key).arg(encode(member)?)).await
    })
    .await
}

async fn query<T: FromRedisValue>(redis: &Redis, cmd: &redis::Cmd) -> Result<T, Exception> {
    cmd.query_async(&mut redis.conn())
        .await
        .map_err(|err| to_exception("redis command failed", err))
}

fn encode<T: Serialize + ?Sized>(value: &T) -> Result<Vec<u8>, Exception> {
    serde_json::to_vec(value).map_err(|err| {
        exception!(
            code = REDIS_VALUE_INVALID,
            "encode redis value failed",
            source = err
        )
    })
}

fn decode<T: DeserializeOwned>(raw: &[u8]) -> Result<T, Exception> {
    serde_json::from_slice(raw).map_err(|err| {
        exception!(
            code = REDIS_VALUE_INVALID,
            "decode redis value failed",
            source = err
        )
    })
}

pub(crate) async fn with_redis_log<T>(
    action: &'static str,
    work: impl Future<Output = Result<T, Exception>>,
) -> Result<T, Exception> {
    let started = Instant::now();
    let result = work.await;
    record_op(
        OpKind::Redis,
        action,
        None,
        &result,
        started.elapsed(),
        REDIS_SLOW,
    );
    result
}
