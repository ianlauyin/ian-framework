use serde::Deserialize;
use sha2::Digest as _;
use sha2::Sha256;
use std::fmt;
use std::marker::PhantomData;
use std::str::FromStr;
use std::sync::Arc;

use crate::app_error;
use crate::app_error::AppError;
use crate::auth::session::Session;
use crate::auth::session::config::SessionConfig;
use crate::auth::session::cookie::SessionCookie;
use crate::auth::session::token;
use crate::redis::ConnectionManager;
use crate::redis::RedisClient;
use crate::redis::redis_script;
use crate::redis::with_redis_log;
use crate::time::hkt_now;

pub const SESSION_STORE_COMMAND_FAILED: &str = "SESSION_STORE_COMMAND_FAILED";

const CREATE_SCRIPT: &str = "
redis.call('SET', KEYS[1], ARGV[1], 'EX', ARGV[2])
redis.call('SADD', KEYS[2], KEYS[1])
redis.call('EXPIRE', KEYS[2], ARGV[2])
local max = tonumber(ARGV[3])
if redis.call('SCARD', KEYS[2]) <= max then
    return
end
local live = {}
for _, member in ipairs(redis.call('SMEMBERS', KEYS[2])) do
    local ttl = redis.call('TTL', member)
    if ttl < 0 then
        redis.call('SREM', KEYS[2], member)
    elseif member ~= KEYS[1] then
        live[#live + 1] = {ttl, member}
    end
end
table.sort(live, function(a, b)
    if a[1] ~= b[1] then
        return a[1] < b[1]
    end
    return a[2] < b[2]
end)
for index = 1, #live + 1 - max do
    redis.call('DEL', live[index][2])
    redis.call('SREM', KEYS[2], live[index][2])
end
";

const REMOVE_SUBJECT_SCRIPT: &str = "
local members = redis.call('SMEMBERS', KEYS[1])
for _, member in ipairs(members) do
    if member ~= ARGV[1] then
        redis.call('DEL', member)
        redis.call('SREM', KEYS[1], member)
    end
end
";

pub struct RedisSessionStore<T = String> {
    inner: Arc<Inner>,
    subject: PhantomData<fn() -> T>,
}

impl<T: FromStr + fmt::Display> RedisSessionStore<T> {
    pub fn new(redis: RedisClient, config: SessionConfig) -> Result<Self, AppError> {
        config.validate()?;
        let cookie = SessionCookie::new(config.cookie_name.clone(), config.idle_ttl_secs);
        Ok(Self {
            inner: Arc::new(Inner {
                redis,
                config,
                cookie,
            }),
            subject: PhantomData,
        })
    }

    pub async fn create(&self, subject: impl Into<T>) -> Result<Session<T>, AppError> {
        let subject = subject.into();
        let token = token::generate_session_token()?;
        let stored = StoredSession {
            subject: subject.to_string(),
            expires_at: now_secs().saturating_add(self.inner.config.absolute_ttl_secs),
        };
        redis_script(CREATE_SCRIPT)
            .key(&self.session_key(&token))
            .key(&self.subject_key(&stored.subject))
            .arg(stored.encode())
            .arg(self.inner.config.idle_ttl_secs)
            .arg(self.inner.config.max_sessions_per_subject)
            .invoke::<()>(&self.inner.redis)
            .await
            .map_err(|err| err.with_code(SESSION_STORE_COMMAND_FAILED))?;
        Ok(Session { token, subject })
    }

    pub async fn load_and_refresh_session(
        &self,
        token: &str,
    ) -> Result<Option<Session<T>>, AppError> {
        let key = self.session_key(token);
        let mut conn = self.connection_manager();
        let raw: Option<String> = with_redis_log("Redis/get", async {
            redis::cmd("GET")
                .arg(&key)
                .query_async(&mut conn)
                .await
                .map_err(store_err)
        })
        .await?;
        let Some(raw) = raw else {
            return Ok(None);
        };
        let now = now_secs();
        let stored = if let Some(stored) = StoredSession::parse(&raw) {
            stored
        } else {
            let stored = StoredSession {
                subject: raw,
                expires_at: now.saturating_add(self.inner.config.absolute_ttl_secs),
            };
            with_redis_log("Redis/set", async {
                redis::cmd("SET")
                    .arg(&key)
                    .arg(stored.encode())
                    .arg("XX")
                    .arg("KEEPTTL")
                    .query_async::<()>(&mut conn)
                    .await
                    .map_err(store_err)
            })
            .await?;
            stored
        };
        let left = stored.expires_at.saturating_sub(now);
        let subject = stored.subject.parse().ok().filter(|_| left > 0);
        let Some(subject) = subject else {
            self.remove(token).await?;
            return Ok(None);
        };
        let (live,): (bool,) = with_redis_log("Redis/expire", async {
            redis::pipe()
                .atomic()
                .cmd("EXPIRE")
                .arg(self.subject_key(&stored.subject))
                .arg(self.inner.config.idle_ttl_secs)
                .ignore()
                .cmd("EXPIRE")
                .arg(&key)
                .arg(left.min(self.inner.config.idle_ttl_secs))
                .query_async(&mut conn)
                .await
                .map_err(store_err)
        })
        .await?;
        if !live {
            return Ok(None);
        }
        Ok(Some(Session {
            token: token.to_owned(),
            subject,
        }))
    }

    pub async fn remove(&self, token: &str) -> Result<(), AppError> {
        let key = self.session_key(token);
        let mut conn = self.connection_manager();
        let raw: Option<String> = with_redis_log("Redis/getdel", async {
            redis::cmd("GETDEL")
                .arg(&key)
                .query_async(&mut conn)
                .await
                .map_err(store_err)
        })
        .await?;
        let Some(raw) = raw else {
            return Ok(());
        };
        let subject = StoredSession::parse(&raw).map_or(raw, |stored| stored.subject);
        with_redis_log("Redis/remove", async {
            redis::cmd("SREM")
                .arg(self.subject_key(&subject))
                .arg(&key)
                .query_async::<()>(&mut conn)
                .await
                .map_err(store_err)
        })
        .await
    }

    pub async fn revoke_subject_sessions(
        &self,
        subject: impl fmt::Display,
    ) -> Result<(), AppError> {
        self.remove_subject_keys(subject, None).await
    }

    pub async fn revoke_other_subject_sessions(
        &self,
        subject: impl fmt::Display,
        keep_token: &str,
    ) -> Result<(), AppError> {
        self.remove_subject_keys(subject, Some(&self.session_key(keep_token)))
            .await
    }

    pub fn cookie(&self) -> &SessionCookie {
        &self.inner.cookie
    }

    pub fn connection_manager(&self) -> ConnectionManager {
        self.inner.redis.conn()
    }

    pub fn session_key(&self, token: &str) -> String {
        let hash = hex::encode(Sha256::digest(token.as_bytes()));
        format!("{}{hash}", self.inner.config.redis_key_prefix)
    }

    pub fn subject_key(&self, subject: impl fmt::Display) -> String {
        let hash = hex::encode(Sha256::digest(subject.to_string().as_bytes()));
        format!("{}subject:{hash}", self.inner.config.redis_key_prefix)
    }

    async fn remove_subject_keys(
        &self,
        subject: impl fmt::Display,
        keep_key: Option<&str>,
    ) -> Result<(), AppError> {
        redis_script(REMOVE_SUBJECT_SCRIPT)
            .key(&self.subject_key(subject))
            .arg(keep_key.unwrap_or_default())
            .invoke::<()>(&self.inner.redis)
            .await
            .map_err(|err| err.with_code(SESSION_STORE_COMMAND_FAILED))
    }
}

impl<T> Clone for RedisSessionStore<T> {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
            subject: PhantomData,
        }
    }
}

impl<T> fmt::Debug for RedisSessionStore<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RedisSessionStore")
            .field("prefix", &self.inner.config.redis_key_prefix)
            .field("cookie_name", &self.inner.config.cookie_name)
            .field("ttl_secs", &self.inner.config.idle_ttl_secs)
            .finish_non_exhaustive()
    }
}

struct Inner {
    redis: RedisClient,
    config: SessionConfig,
    cookie: SessionCookie,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredSession {
    subject: String,
    expires_at: u64,
}

impl StoredSession {
    fn parse(raw: &str) -> Option<Self> {
        serde_json::from_str(raw).ok()
    }

    fn encode(&self) -> String {
        serde_json::json!({ "subject": self.subject, "expires_at": self.expires_at }).to_string()
    }
}

fn now_secs() -> u64 {
    u64::try_from(hkt_now().timestamp()).unwrap_or(0)
}

fn store_err(err: redis::RedisError) -> AppError {
    app_error!(
        code = SESSION_STORE_COMMAND_FAILED,
        "session store command failed",
        source = err,
    )
}
