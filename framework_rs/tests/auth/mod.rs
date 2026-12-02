mod password;
mod session;

use std::env;
use std::time::Duration;

use redis::aio::ConnectionManager;
use redis::aio::ConnectionManagerConfig;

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
    let config = ConnectionManagerConfig::new()
        .set_connection_timeout(Some(Duration::from_secs(2)))
        .set_response_timeout(Some(Duration::from_secs(5)))
        .set_number_of_retries(2);
    match connect(&url, config).await {
        Ok(conn) => Some(conn),
        Err(err) => {
            eprintln!("skipping session store test: {err}");
            None
        }
    }
}
