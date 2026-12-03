use redis::ConnectionInfo;
use redis::IntoConnectionInfo as _;
use redis::aio::{ConnectionManager, ConnectionManagerConfig};

use super::error::{unreachable, url_invalid};
use crate::exception::Exception;

#[derive(Clone)]
pub struct Redis {
    conn: ConnectionManager,
}

impl Redis {
    pub async fn connect(url: &str, config: ConnectionManagerConfig) -> Result<Self, Exception> {
        Self::connect_with(parse_url(url)?, config).await
    }

    pub async fn connect_with(
        info: ConnectionInfo,
        config: ConnectionManagerConfig,
    ) -> Result<Self, Exception> {
        let client = redis::Client::open(info).map_err(url_invalid)?;
        let conn = ConnectionManager::new_with_config(client, config)
            .await
            .map_err(unreachable)?;
        Ok(Self { conn })
    }

    pub const fn from_manager(conn: ConnectionManager) -> Self {
        Self { conn }
    }

    pub(crate) fn conn(&self) -> ConnectionManager {
        self.conn.clone()
    }
}

pub fn parse_url(url: &str) -> Result<ConnectionInfo, Exception> {
    url.into_connection_info().map_err(url_invalid)
}
