mod password;
mod session;

use ian_framework_rs::auth::{SessionConfig, SessionStore};

use crate::redis::connection;

pub(crate) const LIMIT: usize = 5;

pub(crate) async fn store_or_skip() -> Option<SessionStore> {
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
