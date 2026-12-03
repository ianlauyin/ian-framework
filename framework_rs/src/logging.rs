mod event;
mod log_request;
mod log_shipper;
mod logger;
mod mask;
mod record;
pub(crate) mod request_scope;
mod with_log;

pub use event::{LogEvent, LogLevel, LogValue};
pub use log_request::LogRequest;
pub use log_shipper::{
    API_KEY_HEADER_INVALID, HTTP_CLIENT_BUILD_FAILED, HttpLogShipper, LOG_ENCODE_FAILED,
    LOG_SHIP_FAILED, LogShipper,
};
pub use logger::{CAPACITY, CAPACITY_WARN_NOTE, LOGGER_ALREADY_SET, Logger, SHIP_CHUNK};
pub use mask::{DEFAULT_MASK_PATTERNS, MASK_PATTERN_INVALID};
pub use record::record;
pub use with_log::with_log;

pub(crate) use event::new_id;
