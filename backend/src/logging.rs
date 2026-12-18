mod event;
mod log_operation;
mod log_request;
mod log_shipper;
mod logger;
mod record;
mod redaction;
pub(crate) mod request_scope;

pub use event::LogEvent;
pub use event::LogLevel;
pub use event::LogValue;
pub use log_operation::log_operation;
pub use log_request::LogBatchRequest;
pub use log_shipper::API_KEY_HEADER_INVALID;
pub use log_shipper::HTTP_CLIENT_BUILD_FAILED;
pub use log_shipper::HttpLogBatchSender;
pub use log_shipper::LOG_ENCODE_FAILED;
pub use log_shipper::LOG_SHIP_FAILED;
pub use log_shipper::LogBatchSender;
pub use logger::BUFFER_HIGH_WATERMARK_ACTION;
pub use logger::LOG_BUFFER_CAPACITY;
pub use logger::LOGGER_ALREADY_SET;
pub use logger::MAX_LOG_EVENTS_PER_BATCH;
pub use logger::ServerLogger;
pub use record::record_event;
pub use redaction::DEFAULT_REDACTION_PATTERNS;
pub use redaction::MASK_PATTERN_INVALID;

pub(crate) use event::new_id;

#[cfg(test)]
pub(crate) mod test {
    use super::*;
    use crate::http::router::BrowserLogEvent;

    pub(crate) fn http_shipper(app: &'static str, endpoint: &str) -> HttpLogBatchSender {
        HttpLogBatchSender::new(app, endpoint.to_owned(), "APP_KEY").unwrap()
    }

    pub(crate) fn default_shipper(app: &'static str) -> HttpLogBatchSender {
        http_shipper(app, "https://logs.example")
    }

    pub(crate) fn default_mask_patterns() -> Vec<String> {
        DEFAULT_REDACTION_PATTERNS
            .iter()
            .map(|pattern| pattern.to_string())
            .collect()
    }

    pub(crate) fn logger(shipper: HttpLogBatchSender) -> ServerLogger {
        ServerLogger::new(shipper, default_mask_patterns()).unwrap()
    }

    pub(crate) fn client_log_event(event: &LogEvent) -> BrowserLogEvent {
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
