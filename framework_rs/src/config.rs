pub use ian_framework_rs_macros::Config;

use crate::app::STARTUP_FAILED;
use crate::env;
use crate::exception;
use crate::exception::Exception;
#[cfg(feature = "gcp")]
use crate::gcp::SecretManager;
use crate::logging::LogEvent;
use crate::logging::Logger;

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
pub trait Field: Sized {
    fn from_value(name: &str, value: Option<String>) -> Result<Self, Exception>;
}

impl Field for String {
    fn from_value(name: &str, value: Option<String>) -> Result<Self, Exception> {
        value.ok_or_else(|| exception!(code = env::ENV_MISSING, format!("{name} is required")))
    }
}

impl Field for Option<String> {
    fn from_value(_name: &str, value: Option<String>) -> Result<Self, Exception> {
        Ok(value)
    }
}

#[doc(hidden)]
pub fn env<T: Field>(name: &str, errors: &mut Vec<Exception>) -> Option<T> {
    env::optional(name)
        .and_then(|value| T::from_value(name, value))
        .map_err(|err| errors.push(err))
        .ok()
}

#[cfg(feature = "gcp")]
#[doc(hidden)]
pub async fn secret<T: Field>(name: &str, errors: &mut Vec<Exception>) -> Option<T> {
    read_secret(name)
        .await
        .and_then(|value| T::from_value(name, value))
        .map_err(|err| errors.push(err))
        .ok()
}

#[cfg(feature = "gcp")]
async fn read_secret(name: &str) -> Result<Option<String>, Exception> {
    if let Ok(Some(secrets)) = SecretManager::shared().await
        && let Ok(Some(value)) = secrets.access_latest(name).await
    {
        return Ok(Some(value));
    }
    env::optional(name)
}
