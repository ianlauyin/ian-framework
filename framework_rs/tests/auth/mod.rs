mod password;
mod session;

use std::env;

use redis::aio::ConnectionManager;

use ian_framework_rs::auth::{SessionConfig, SessionStore};
use ian_framework_rs::redis::connect;

pub(crate) const LIMIT: usize = 5;

pub(crate) async fn store_or_skip() -> Option<SessionStore> {
    let conn = connection().await?;
    let mut bytes = [0_u8; 8];
    getrandom::fill(&mut bytes).unwrap();
    let config = SessionConfig {
        prefix: format!("my-app-test:{}:", hex::encode(bytes)),
        cookie_name: "sid".to_owned(),
        ttl_secs: 60,
        absolute_ttl_secs: 3600,
        max_sessions_per_subject: LIMIT,
    };
    SessionStore::new(conn, config).ok()
}

#[expect(clippy::print_stderr, reason = "a skipped test tells why")]
pub(crate) async fn connection() -> Option<ConnectionManager> {
    let url = env::var("REDIS_URL").unwrap_or_else(|_| "redis://127.0.0.1:6379".into());
    match connect(&url).await {
        Ok(conn) => Some(conn),
        Err(err) => {
            eprintln!("skipping session store test: {err}");
            None
        }
    }
}
