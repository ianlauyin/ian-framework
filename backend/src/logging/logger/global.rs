use std::sync::OnceLock;

use super::ServerLogger;
use crate::app_error;
use crate::app_error::AppError;

static LOGGER: OnceLock<ServerLogger> = OnceLock::new();

pub const LOGGER_ALREADY_SET: &str = "LOGGER_ALREADY_SET";

pub(super) fn set(logger: ServerLogger) -> Result<(), AppError> {
    if LOGGER.set(logger).is_err() {
        return Err(app_error!(
            code = LOGGER_ALREADY_SET,
            "logger is already set"
        ));
    }
    Ok(())
}

pub(super) fn get() -> Option<&'static ServerLogger> {
    LOGGER.get()
}
