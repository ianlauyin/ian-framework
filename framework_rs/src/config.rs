pub use ian_framework_rs_macros::Config;

use crate::app::STARTUP_FAILED;
use crate::env;
use crate::exception::Exception;
#[cfg(feature = "gcp")]
use crate::gcp::SecretManager;
use crate::logging::{LogEvent, Logger};

pub trait Config: Sized {
    fn load(errors: &mut Vec<Exception>) -> impl Future<Output = Option<Self>> + Send;
}

pub async fn load_config<T: Config>() -> Option<T> {
    let mut errors = Vec::new();
    let config = T::load(&mut errors).await;
    if config.is_none() {
        let events = errors
            .iter()
            .map(|err| {
                LogEvent::error(STARTUP_FAILED, "configuration is not valid")
                    .with_context("cause", err.message())
            })
            .collect();
        if let Err(err) = Logger::direct_send(events).await {
            tracing::error!(error = %err, "startup log send failed");
        }
    }
    config
}

#[doc(hidden)]
pub fn env(name: &str, errors: &mut Vec<Exception>) -> Option<String> {
    env::required(name).map_err(|err| errors.push(err)).ok()
}

#[cfg(feature = "gcp")]
#[doc(hidden)]
pub async fn secret(name: &str, errors: &mut Vec<Exception>) -> Option<String> {
    read_secret(name).await.map_err(|err| errors.push(err)).ok()
}

#[cfg(feature = "gcp")]
async fn read_secret(name: &str) -> Result<String, Exception> {
    if let Some(secrets) = SecretManager::shared().await?
        && let Some(value) = secrets.access_latest(name).await?
    {
        return Ok(value);
    }
    env::required(name)
}
