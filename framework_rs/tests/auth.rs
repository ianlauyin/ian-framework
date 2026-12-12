mod session;

use std::fmt::Display;
use std::str::FromStr;

use ian_framework_rs::auth::SessionConfig;
use ian_framework_rs::auth::SessionStore;

use crate::redis::connection;

pub(crate) const LIMIT: usize = 5;

pub(crate) async fn store_or_skip() -> Option<SessionStore> {
    typed_store_or_skip().await
}

pub(crate) async fn typed_store_or_skip<T: FromStr + Display>() -> Option<SessionStore<T>> {
    let redis = connection().await?;
    let mut bytes = [0_u8; 8];
    getrandom::fill(&mut bytes).unwrap();
    let config = SessionConfig {
        prefix: format!("my-app-test:{}:", hex::encode(bytes)),
        cookie_name: "sid".to_owned(),
        ttl_secs: 60,
        absolute_ttl_secs: 3600,
        max_sessions_per_subject: LIMIT,
    };
    SessionStore::new(redis, config).ok()
}
