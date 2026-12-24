use serde::Deserialize;
use sha2::Digest as _;
use sha2::Sha256;
use std::fmt;
use std::marker::PhantomData;
use std::str::FromStr;
use std::sync::Arc;

use crate::auth::session::Session;
use crate::auth::session::config::SessionConfig;
use crate::auth::session::cookie::SessionCookie;
use crate::auth::session::token;
use crate::exception;
use crate::exception::Exception;
use crate::redis::ConnectionManager;
use crate::redis::Redis;
use crate::redis::script;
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

pub struct SessionStore<T = String> {
    inner: Arc<Inner>,
    subject: PhantomData<fn() -> T>,
}

impl<T: FromStr + fmt::Display> SessionStore<T> {
    pub fn new(redis: Redis, config: SessionConfig) -> Result<Self, Exception> {
        config.check()?;
        let cookie = SessionCookie::new(config.cookie_name.clone(), config.ttl_secs);
        Ok(Self {
            inner: Arc::new(Inner { redis, config, cookie }),
            subject: PhantomData,
        })
    }

    pub async fn create(&self, subject: impl Into<T>) -> Result<Session<T>, Exception> {
        let subject = subject.into();
        let token = token::random_token()?;
        let stored = Stored {
            subject: subject.to_string(),
            expires_at: now_secs().saturating_add(self.inner.config.absolute_ttl_secs),
        };
        script(CREATE_SCRIPT)
            .key(&self.key(&token))
            .key(&self.subject_key(&stored.subject))
            .arg(stored.encode())
            .arg(self.inner.config.ttl_secs)
            .arg(self.inner.config.max_sessions_per_subject)
            .invoke::<()>(&self.inner.redis)
            .await
            .map_err(|err| exception!(code = SESSION_STORE_COMMAND_FAILED, "session store command failed", source = err))?;
        Ok(Session { token, subject })
    }

    pub async fn load(&self, token: &str) -> Result<Option<Session<T>>, Exception> {
        let key = self.key(token);
        let mut conn = self.conn();
        let raw: Option<String> = with_redis_log("Redis/get", async {
            redis::cmd("GET")
                .arg(&key)
                .query_async(&mut conn)
                .await
                .map_err(|err| exception!(code = SESSION_STORE_COMMAND_FAILED, "session store command failed", source = err))
        })
        .await?;
        let Some(raw) = raw else {
            return Ok(None);
        };
        let now = now_secs();
        let stored = if let Some(stored) = Stored::parse(&raw) {
            stored
        } else {
            let stored = Stored {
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
                    .map_err(|err| exception!(code = SESSION_STORE_COMMAND_FAILED, "session store command failed", source = err))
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
                .arg(self.inner.config.ttl_secs)
                .ignore()
                .cmd("EXPIRE")
                .arg(&key)
                .arg(left.min(self.inner.config.ttl_secs))
                .query_async(&mut conn)
                .await
                .map_err(|err| exception!(code = SESSION_STORE_COMMAND_FAILED, "session store command failed", source = err))
        })
        .await?;
        if !live {
            return Ok(None);
        }
        Ok(Some(Session { token: token.to_owned(), subject }))
    }

    pub async fn remove(&self, token: &str) -> Result<(), Exception> {
        let key = self.key(token);
        let mut conn = self.conn();
        let raw: Option<String> = with_redis_log("Redis/getdel", async {
            redis::cmd("GETDEL")
                .arg(&key)
                .query_async(&mut conn)
                .await
                .map_err(|err| exception!(code = SESSION_STORE_COMMAND_FAILED, "session store command failed", source = err))
        })
        .await?;
        let Some(raw) = raw else {
            return Ok(());
        };
        let subject = Stored::parse(&raw).map_or(raw, |stored| stored.subject);
        with_redis_log("Redis/remove", async {
            redis::cmd("SREM")
                .arg(self.subject_key(&subject))
                .arg(&key)
                .query_async::<()>(&mut conn)
                .await
                .map_err(|err| exception!(code = SESSION_STORE_COMMAND_FAILED, "session store command failed", source = err))
        })
        .await
    }

    pub async fn remove_subject(&self, subject: impl fmt::Display) -> Result<(), Exception> {
        self.remove_subject_keys(subject, None).await
    }

    pub async fn remove_subject_except(&self, subject: impl fmt::Display, keep_token: &str) -> Result<(), Exception> {
        self.remove_subject_keys(subject, Some(&self.key(keep_token))).await
    }

    pub fn cookie(&self) -> &SessionCookie {
        &self.inner.cookie
    }

    pub fn conn(&self) -> ConnectionManager {
        self.inner.redis.conn()
    }

    pub fn key(&self, token: &str) -> String {
        let hash = hex::encode(Sha256::digest(token.as_bytes()));
        format!("{}{hash}", self.inner.config.prefix)
    }

    pub fn subject_key(&self, subject: impl fmt::Display) -> String {
        let hash = hex::encode(Sha256::digest(subject.to_string().as_bytes()));
        format!("{}subject:{hash}", self.inner.config.prefix)
    }

    async fn remove_subject_keys(&self, subject: impl fmt::Display, keep_key: Option<&str>) -> Result<(), Exception> {
        script(REMOVE_SUBJECT_SCRIPT)
            .key(&self.subject_key(subject))
            .arg(keep_key.unwrap_or_default())
            .invoke::<()>(&self.inner.redis)
            .await
            .map_err(|err| exception!(code = SESSION_STORE_COMMAND_FAILED, "session store command failed", source = err))
    }
}

impl<T> Clone for SessionStore<T> {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
            subject: PhantomData,
        }
    }
}

impl<T> fmt::Debug for SessionStore<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SessionStore")
            .field("prefix", &self.inner.config.prefix)
            .field("cookie_name", &self.inner.config.cookie_name)
            .field("ttl_secs", &self.inner.config.ttl_secs)
            .finish_non_exhaustive()
    }
}

struct Inner {
    redis: Redis,
    config: SessionConfig,
    cookie: SessionCookie,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Stored {
    subject: String,
    expires_at: u64,
}

impl Stored {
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
