use std::time::Duration;
use std::time::Instant;

use redis::FromRedisValue;
use serde::Serialize;
use serde::de::DeserializeOwned;

use super::client::RedisClient;
use super::error::REDIS_VALUE_INVALID;
use super::error::to_exception;
use crate::app_error;
use crate::app_error::AppError;
use crate::logging::request_scope::OperationKind;
use crate::logging::request_scope::record_request_operation;

const SLOW_COMMAND_THRESHOLD: Duration = Duration::from_millis(100);

pub async fn get<T: DeserializeOwned>(
    redis: &RedisClient,
    key: &str,
) -> Result<Option<T>, AppError> {
    with_redis_log("Redis/get", async {
        let raw: Option<Vec<u8>> = execute_command(redis, redis::cmd("GET").arg(key)).await?;
        raw.map(|raw| decode_json_value(&raw)).transpose()
    })
    .await
}

pub async fn set<T: Serialize + ?Sized>(
    redis: &RedisClient,
    key: &str,
    value: &T,
    ttl: Option<Duration>,
) -> Result<(), AppError> {
    with_redis_log("Redis/set", async {
        let mut cmd = redis::cmd("SET");
        cmd.arg(key).arg(encode_json_value(value)?);
        if let Some(ttl) = ttl {
            cmd.arg("PX")
                .arg(u64::try_from(ttl.as_millis()).unwrap_or(u64::MAX));
        }
        execute_command(redis, &cmd).await
    })
    .await
}

pub async fn delete(redis: &RedisClient, key: &str) -> Result<bool, AppError> {
    with_redis_log("Redis/delete", async {
        execute_command(redis, redis::cmd("DEL").arg(key)).await
    })
    .await
}

pub async fn set_add<T: Serialize + ?Sized>(
    redis: &RedisClient,
    key: &str,
    member: &T,
) -> Result<bool, AppError> {
    with_redis_log("Redis/add", async {
        execute_command(
            redis,
            redis::cmd("SADD").arg(key).arg(encode_json_value(member)?),
        )
        .await
    })
    .await
}

pub async fn set_remove<T: Serialize + ?Sized>(
    redis: &RedisClient,
    key: &str,
    member: &T,
) -> Result<bool, AppError> {
    with_redis_log("Redis/remove", async {
        execute_command(
            redis,
            redis::cmd("SREM").arg(key).arg(encode_json_value(member)?),
        )
        .await
    })
    .await
}

pub async fn set_members<T: DeserializeOwned>(
    redis: &RedisClient,
    key: &str,
) -> Result<Vec<T>, AppError> {
    with_redis_log("Redis/members", async {
        let raw: Vec<Vec<u8>> = execute_command(redis, redis::cmd("SMEMBERS").arg(key)).await?;
        raw.iter().map(|raw| decode_json_value(raw)).collect()
    })
    .await
}

pub async fn set_contains<T: Serialize + ?Sized>(
    redis: &RedisClient,
    key: &str,
    member: &T,
) -> Result<bool, AppError> {
    with_redis_log("Redis/contains", async {
        execute_command(
            redis,
            redis::cmd("SISMEMBER")
                .arg(key)
                .arg(encode_json_value(member)?),
        )
        .await
    })
    .await
}

async fn execute_command<T: FromRedisValue>(
    redis: &RedisClient,
    cmd: &redis::Cmd,
) -> Result<T, AppError> {
    cmd.query_async(&mut redis.conn())
        .await
        .map_err(|err| to_exception("redis command failed", err))
}

fn encode_json_value<T: Serialize + ?Sized>(value: &T) -> Result<Vec<u8>, AppError> {
    serde_json::to_vec(value).map_err(|err| {
        app_error!(
            code = REDIS_VALUE_INVALID,
            "encode redis value failed",
            source = err
        )
    })
}

fn decode_json_value<T: DeserializeOwned>(raw: &[u8]) -> Result<T, AppError> {
    serde_json::from_slice(raw).map_err(|err| {
        app_error!(
            code = REDIS_VALUE_INVALID,
            "decode redis value failed",
            source = err
        )
    })
}

pub(crate) async fn with_redis_log<T>(
    action: &'static str,
    work: impl Future<Output = Result<T, AppError>>,
) -> Result<T, AppError> {
    let started = Instant::now();
    let result = work.await;
    record_request_operation(
        OperationKind::RedisClient,
        action,
        None,
        &result,
        started.elapsed(),
        SLOW_COMMAND_THRESHOLD,
    );
    result
}
