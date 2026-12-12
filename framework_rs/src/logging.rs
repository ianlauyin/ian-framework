mod event;
mod log_request;
mod log_shipper;
mod logger;
mod mask;
mod record;
pub(crate) mod request_scope;
mod with_log;

pub use event::LogEvent;
pub use event::LogLevel;
pub use event::LogValue;
pub use log_request::LogRequest;
pub use log_shipper::API_KEY_HEADER_INVALID;
pub use log_shipper::HTTP_CLIENT_BUILD_FAILED;
pub use log_shipper::HttpLogShipper;
pub use log_shipper::LOG_ENCODE_FAILED;
pub use log_shipper::LOG_SHIP_FAILED;
pub use log_shipper::LogShipper;
pub use logger::CAPACITY;
pub use logger::CAPACITY_WARN_NOTE;
pub use logger::LOGGER_ALREADY_SET;
pub use logger::Logger;
pub use logger::SHIP_CHUNK;
pub use mask::DEFAULT_MASK_PATTERNS;
pub use mask::MASK_PATTERN_INVALID;
pub use record::record;
pub use with_log::with_log;

pub(crate) use event::new_id;

#[cfg(test)]
pub(crate) mod test {
    use super::*;
    use crate::http::router::ClientLogEvent;

    pub(crate) fn http_shipper(app: &'static str, endpoint: &str) -> HttpLogShipper {
        HttpLogShipper::new(app, endpoint.to_owned(), "APP_KEY").unwrap()
    }

    pub(crate) fn default_shipper(app: &'static str) -> HttpLogShipper {
        http_shipper(app, "https://logs.example")
    }

    pub(crate) fn default_mask_patterns() -> Vec<String> {
        DEFAULT_MASK_PATTERNS
            .iter()
            .map(|pattern| pattern.to_string())
            .collect()
    }

    pub(crate) fn logger(shipper: HttpLogShipper) -> Logger {
        Logger::new(shipper, default_mask_patterns()).unwrap()
    }

    pub(crate) fn client_log_event(event: &LogEvent) -> ClientLogEvent {
        let mut wire = serde_json::to_value(event).unwrap();
        let fields = wire.as_object_mut().unwrap();
        for (snake, camel) in [
            ("latency_ms", "latencyMs"),
            ("error_message", "errorMessage"),
        ] {
            if let Some(value) = fields.remove(snake) {
                fields.insert(camel.to_owned(), value);
            }
        }
        serde_json::from_value(wire).unwrap()
    }

    pub(crate) fn assert_uuid_v7(id: &str) {
        let uuid = uuid::Uuid::parse_str(id).unwrap();
        assert_eq!(uuid.get_version_num(), 7);
    }
}
