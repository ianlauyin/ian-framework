use std::collections::BTreeMap;
use std::time::Duration;

use chrono::DateTime;
use chrono::FixedOffset;
use serde::Deserialize;
use serde::Serialize;
use serde_json::Number;
use uuid::Uuid;

use crate::app_error::AppError;
use crate::time::hkt_now;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LogLevel {
    Info,
    Warn,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum LogValue {
    Bool(bool),
    Number(Number),
    String(String),
}

impl From<&str> for LogValue {
    fn from(value: &str) -> Self {
        LogValue::String(value.to_owned())
    }
}

impl From<String> for LogValue {
    fn from(value: String) -> Self {
        LogValue::String(value)
    }
}

impl From<bool> for LogValue {
    fn from(value: bool) -> Self {
        LogValue::Bool(value)
    }
}

impl From<u64> for LogValue {
    fn from(value: u64) -> Self {
        LogValue::Number(value.into())
    }
}

impl From<f64> for LogValue {
    fn from(value: f64) -> Self {
        match Number::from_f64(value) {
            Some(number) => LogValue::Number(number),
            None => LogValue::String(value.to_string()),
        }
    }
}

impl PartialEq<&str> for LogValue {
    fn eq(&self, other: &&str) -> bool {
        matches!(self, LogValue::String(text) if text == other)
    }
}

impl PartialEq<serde_json::Value> for LogValue {
    fn eq(&self, other: &serde_json::Value) -> bool {
        serde_json::to_value(self).is_ok_and(|value| &value == other)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogEvent {
    #[serde(rename = "ts")]
    pub timestamp: DateTime<FixedOffset>,
    pub id: String,
    pub action: String,
    #[serde(rename = "latency_ms")]
    pub elapsed_ms: u64,
    pub level: LogLevel,
    #[serde(default)]
    pub error_message: Option<String>,
    pub context: BTreeMap<String, LogValue>,
    pub extra: BTreeMap<String, LogValue>,
}

impl LogEvent {
    pub fn info(action: impl Into<String>) -> LogEvent {
        Self::build(action.into(), LogLevel::Info, None)
    }

    pub fn warn(action: impl Into<String>) -> LogEvent {
        Self::build(action.into(), LogLevel::Warn, None)
    }

    pub fn warn_with_message(
        action: impl Into<String>,
        error_message: impl Into<String>,
    ) -> LogEvent {
        Self::build(action.into(), LogLevel::Warn, Some(error_message.into()))
    }

    pub fn error(action: impl Into<String>, error_message: impl Into<String>) -> LogEvent {
        Self::build(action.into(), LogLevel::Error, Some(error_message.into()))
    }

    pub fn warn_from_error(action: impl Into<String>, app_error: &AppError) -> LogEvent {
        Self::build(
            action.into(),
            LogLevel::Warn,
            Some(exception_text(app_error)),
        )
    }

    pub fn error_from_error(action: impl Into<String>, app_error: &AppError) -> LogEvent {
        Self::build(
            action.into(),
            LogLevel::Error,
            Some(exception_text(app_error)),
        )
    }

    pub fn with_context(mut self, key: impl Into<String>, value: impl Into<LogValue>) -> LogEvent {
        self.context.insert(key.into(), value.into());
        self
    }

    pub fn with_extra(mut self, key: impl Into<String>, value: impl Into<LogValue>) -> LogEvent {
        self.extra.insert(key.into(), value.into());
        self
    }

    pub fn with_latency(mut self, elapsed: Duration) -> LogEvent {
        self.elapsed_ms = u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX);
        self
    }

    pub fn build(action: String, level: LogLevel, error_message: Option<String>) -> LogEvent {
        LogEvent {
            timestamp: hkt_now(),
            id: new_id(),
            action,
            elapsed_ms: 0,
            level,
            error_message,
            context: BTreeMap::new(),
            extra: BTreeMap::new(),
        }
    }
}

pub(crate) fn new_id() -> String {
    Uuid::now_v7().to_string()
}

fn exception_text(app_error: &AppError) -> String {
    format!("{app_error}\n{}", String::from(app_error))
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::app_error;
    use crate::logging;

    #[test]
    fn a_missing_schema_field_is_rejected() {
        let json = r#"{"ts":"2026-10-18T12:00:00Z","action":"note"}"#;
        serde_json::from_str::<LogEvent>(json).unwrap_err();
    }

    fn sample() -> LogEvent {
        let mut event = LogEvent::info("GET /health");
        event.timestamp = DateTime::parse_from_rfc3339("2026-10-18T20:00:00+08:00").unwrap();
        event.id = "req-1".to_owned();
        event
            .context
            .insert("ip".to_owned(), "203.0.113.8".to_owned().into());
        event
            .context
            .insert("user_agent".to_owned(), "demo-agent".to_owned().into());
        event.elapsed_ms = 12;
        event.extra.insert("region".to_owned(), "asia".into());
        event
    }

    #[test]
    fn json_object_has_every_schema_field() {
        let json = serde_json::to_string(&sample()).unwrap();
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();
        for key in [
            "ts",
            "id",
            "action",
            "latency_ms",
            "level",
            "context",
            "extra",
        ] {
            assert!(value.get(key).is_some(), "{key}");
        }
        assert!(value.get("app").is_none());
        assert!(value.get("project").is_none());
        assert_eq!(value["ts"], "2026-10-18T20:00:00+08:00");
        assert_eq!(value["id"], "req-1");
        assert!(value.get("ip").is_none());
        assert!(value.get("user_agent").is_none());
        assert_eq!(value["context"]["ip"], "203.0.113.8");
        assert_eq!(value["context"]["user_agent"], "demo-agent");
        assert_eq!(value["action"], "GET /health");
        assert!(value.get("request").is_none());
        assert!(value.get("request_id").is_none());
        assert!(value.get("method").is_none());
        assert!(value.get("path").is_none());
        assert_eq!(value["latency_ms"], 12);
        assert_eq!(value["level"], "info");
        assert_eq!(value["extra"]["region"], "asia");
    }

    #[test]
    fn empty_http_fields_are_null_or_empty() {
        let json = serde_json::to_string(&LogEvent::warn("")).unwrap();
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert!(value.get("app").is_none());
        assert!(value.get("project").is_none());
        logging::test::assert_uuid_v7(value["id"].as_str().unwrap());
        assert!(value["context"].as_object().unwrap().is_empty());
        assert_eq!(value["action"], "");
        assert!(value.get("request").is_none());
        assert_eq!(value["latency_ms"], 0);
        assert_eq!(value["level"], "warn");
        assert!(value["extra"].as_object().unwrap().is_empty());
    }

    #[test]
    fn json_object_round_trips() {
        let event = sample();
        let parsed: LogEvent =
            serde_json::from_str(&serde_json::to_string(&event).unwrap()).unwrap();
        assert_eq!(parsed, event);
    }

    #[test]
    fn a_new_event_ts_has_the_hkt_offset() {
        let value = serde_json::to_value(LogEvent::info("")).unwrap();
        assert!(value["ts"].as_str().unwrap().ends_with("+08:00"));
    }

    #[test]
    fn a_utc_ts_is_accepted() {
        let mut value = serde_json::to_value(sample()).unwrap();
        value["ts"] = serde_json::json!("2026-10-18T12:00:00Z");
        let parsed: LogEvent = serde_json::from_value(value).unwrap();
        assert_eq!(parsed.timestamp, sample().timestamp);
        assert_eq!(parsed.timestamp.offset().local_minus_utc(), 0);
    }

    #[test]
    fn context_and_extra_accept_only_a_string_a_number_or_a_bool() {
        for field in ["context", "extra"] {
            for good in [
                serde_json::json!("text"),
                serde_json::json!(1),
                serde_json::json!(1.5),
                serde_json::json!(true),
            ] {
                let mut value = serde_json::to_value(sample()).unwrap();
                value[field]["k"] = good.clone();
                let event = serde_json::from_value::<LogEvent>(value).unwrap();
                let fields = if field == "context" {
                    event.context
                } else {
                    event.extra
                };
                assert_eq!(fields["k"], good);
            }
            for bad in [
                serde_json::json!(null),
                serde_json::json!({"a": 1}),
                serde_json::json!([1]),
            ] {
                let mut value = serde_json::to_value(sample()).unwrap();
                value[field]["k"] = bad;
                serde_json::from_value::<LogEvent>(value).unwrap_err();
            }
        }
    }

    #[test]
    fn constructors_set_the_level_and_the_message() {
        let info = LogEvent::info("a");
        assert_eq!(
            (info.level, info.error_message.as_deref()),
            (LogLevel::Info, None)
        );
        let warn = LogEvent::warn("a");
        assert_eq!(
            (warn.level, warn.error_message.as_deref()),
            (LogLevel::Warn, None)
        );
        let warn = LogEvent::warn_with_message("a", "slow");
        assert_eq!(warn.error_message.as_deref(), Some("slow"));
        let error = LogEvent::error("a", "boom");
        assert_eq!(error.level, LogLevel::Error);
        assert_eq!(error.error_message.as_deref(), Some("boom"));
        logging::test::assert_uuid_v7(&error.id);
        assert!(error.context.is_empty());
        assert!(error.extra.is_empty());
    }

    #[test]
    fn a_constructor_does_not_truncate_the_action() {
        let long = "x".repeat(500);
        assert_eq!(LogEvent::info(long.clone()).action, long);
        let message = LogEvent::error("a", long.clone());
        assert_eq!(message.error_message.as_deref(), Some(long.as_str()));
    }

    #[test]
    fn a_warn_event_may_have_error_message() {
        let mut value = serde_json::to_value(LogEvent::warn("x")).unwrap();
        assert!(value["error_message"].is_null());
        assert_eq!(
            serde_json::from_value::<LogEvent>(value.clone())
                .unwrap()
                .error_message
                .as_deref(),
            None
        );
        value["error_message"] = serde_json::json!("slow");
        let parsed: LogEvent = serde_json::from_value(value).unwrap();
        assert_eq!(parsed.error_message.as_deref(), Some("slow"));
    }

    #[test]
    fn a_non_string_error_message_is_rejected() {
        for bad in [
            serde_json::json!(123),
            serde_json::json!({"a": 1}),
            serde_json::json!([1]),
            serde_json::json!(true),
        ] {
            let mut value = serde_json::to_value(LogEvent::error("x", "boom")).unwrap();
            value["error_message"] = bad;
            serde_json::from_value::<LogEvent>(value).unwrap_err();
        }
        let mut value = serde_json::to_value(LogEvent::error("x", "boom")).unwrap();
        value["error_message"] = serde_json::json!(null);
        let parsed: LogEvent = serde_json::from_value(value).unwrap();
        assert_eq!(parsed.error_message.as_deref(), None);
    }

    #[test]
    fn the_builders_add_the_fields_and_the_latency() {
        let event = LogEvent::info("a")
            .with_context("user_id", "u-1")
            .with_context("user_id", "u-2")
            .with_extra("count", 2_u64)
            .with_extra("ok", true)
            .with_latency(Duration::from_millis(1500));
        assert_eq!(event.context.len(), 1);
        assert_eq!(event.context["user_id"], "u-2");
        assert_eq!(event.extra["count"], serde_json::json!(2));
        assert_eq!(event.extra["ok"], serde_json::json!(true));
        assert_eq!(event.elapsed_ms, 1500);
        let long = LogEvent::info("a").with_latency(Duration::MAX);
        assert_eq!(long.elapsed_ms, u64::MAX);
    }

    #[test]
    fn an_event_from_an_exception_has_the_message_and_the_trace() {
        let root = app_error!(code = "ENV_INVALID", "port is not a number");
        let top = app_error!(code = "ENV_MISSING", "app cannot start", source = root);
        let error = LogEvent::error_from_error("a", &top);
        assert_eq!(error.level, LogLevel::Error);
        let text = error.error_message.as_deref().unwrap();
        assert!(text.starts_with("app cannot start\n0: ERROR [ENV_MISSING] app cannot start at "));
        assert!(text.contains("\n1: ERROR [ENV_INVALID] port is not a number at "));
        let warn = LogEvent::warn_from_error("a", &top);
        assert_eq!(warn.level, LogLevel::Warn);
        assert_eq!(warn.error_message, error.error_message);
    }
}
