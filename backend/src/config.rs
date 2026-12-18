pub use ian_framework_backend_derive::AppConfig;

use crate::app_error;
use crate::app_error::AppError;
use crate::env;
#[cfg(feature = "gcp")]
use crate::gcp::SecretManagerClient;
use crate::logging::LogEvent;
use crate::logging::ServerLogger;
use crate::server::STARTUP_FAILED;

pub trait AppConfig: Sized {
    fn load(errors: &mut Vec<AppError>) -> impl Future<Output = Option<Self>> + Send;
}

pub async fn load_app_config<T: AppConfig>() -> Option<T> {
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
        if let Err(err) = ServerLogger::send_unbuffered(events).await {
            tracing::error!(error = %err, "startup log send failed");
        }
    }
    config
}

#[doc(hidden)]
pub trait ConfigField: Sized {
    fn from_value(name: &str, value: Option<String>) -> Result<Self, AppError>;
}

impl ConfigField for String {
    fn from_value(name: &str, value: Option<String>) -> Result<Self, AppError> {
        value.ok_or_else(|| app_error!(code = env::ENV_MISSING, format!("{name} is required")))
    }
}

impl ConfigField for Option<String> {
    fn from_value(_name: &str, value: Option<String>) -> Result<Self, AppError> {
        Ok(value)
    }
}

#[doc(hidden)]
pub fn load_env_field<T: ConfigField>(name: &str, errors: &mut Vec<AppError>) -> Option<T> {
    env::read_optional(name)
        .and_then(|value| T::from_value(name, value))
        .map_err(|err| errors.push(err))
        .ok()
}

#[cfg(feature = "gcp")]
#[doc(hidden)]
pub async fn load_secret_field<T: ConfigField>(
    name: &str,
    errors: &mut Vec<AppError>,
) -> Option<T> {
    read_secret_or_env(name)
        .await
        .and_then(|value| T::from_value(name, value))
        .map_err(|err| errors.push(err))
        .ok()
}

#[cfg(feature = "gcp")]
async fn read_secret_or_env(name: &str) -> Result<Option<String>, AppError> {
    if let Some(secrets) = SecretManagerClient::shared_client().await?
        && let Some(value) = secrets.access_latest_secret_text(name).await?
    {
        return Ok(Some(value));
    }
    env::read_optional(name)
}
