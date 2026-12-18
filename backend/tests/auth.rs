mod session;

use std::fmt::Display;
use std::str::FromStr;

use ian_framework_backend::auth::RedisSessionStore;
use ian_framework_backend::auth::SessionConfig;

use crate::redis::connection;

pub(crate) const LIMIT: usize = 5;

pub(crate) async fn store_or_skip() -> Option<RedisSessionStore> {
    typed_store_or_skip().await
}

pub(crate) async fn typed_store_or_skip<T: FromStr + Display>() -> Option<RedisSessionStore<T>> {
    let redis = connection().await?;
    let mut bytes = [0_u8; 8];
    getrandom::fill(&mut bytes).unwrap();
    let config = SessionConfig {
        redis_key_prefix: format!("my-app-test:{}:", hex::encode(bytes)),
        cookie_name: "sid".to_owned(),
        idle_ttl_secs: 60,
        absolute_ttl_secs: 3600,
        max_sessions_per_subject: LIMIT,
    };
    RedisSessionStore::new(redis, config).ok()
}
