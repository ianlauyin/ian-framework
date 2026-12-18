use std::borrow::Cow;

use super::LogEvent;
use super::LogValue;
use crate::app_error;
use crate::app_error::AppError;

pub const MASK_PATTERN_INVALID: &str = "MASK_PATTERN_INVALID";

pub(super) const REDACTION_TEXT: &str = "***";

pub const DEFAULT_REDACTION_PATTERNS: [&str; 7] = [
    "(?i)password",
    "(?i)passwd",
    "(?i)secret",
    "(?i)token",
    "(?i)authorization",
    "(?i)api[_-]?key",
    "(?i)cookie",
];

pub(super) struct LogRedactor {
    names: Option<regex::Regex>,
    pairs: Vec<regex::Regex>,
}

impl LogRedactor {
    pub(super) fn new(patterns: &[String]) -> Result<Self, AppError> {
        if patterns.is_empty() {
            return Ok(Self {
                names: None,
                pairs: Vec::new(),
            });
        }
        for pattern in patterns {
            compile(pattern, pattern)?;
        }
        let any = patterns
            .iter()
            .map(|pattern| format!("(?:{pattern})"))
            .collect::<Vec<_>>()
            .join("|");
        let pairs = [json_member, name_value, name_line]
            .iter()
            .map(|form| compile(&any, &form(&any)))
            .collect::<Result<_, _>>()?;
        Ok(Self {
            names: Some(compile(&any, &any)?),
            pairs,
        })
    }

    pub(super) fn mask_event(&self, event: &mut LogEvent) {
        for (key, value) in &mut event.context {
            self.mask_entry(key, value);
        }
        for (key, value) in &mut event.extra {
            self.mask_entry(key, value);
        }
        if let Some(text) = &mut event.error_message {
            self.mask_text(text);
        }
    }

    fn mask_entry(&self, key: &str, value: &mut LogValue) {
        if self.names.as_ref().is_some_and(|names| names.is_match(key)) {
            *value = LogValue::String(REDACTION_TEXT.to_owned());
        } else if let LogValue::String(text) = value {
            self.mask_text(text);
        }
    }

    fn mask_text(&self, text: &mut String) {
        for pair in &self.pairs {
            if let Cow::Owned(masked) = pair.replace_all(text, REDACTION_TEXT) {
                *text = masked;
            }
        }
    }
}

fn json_member(pattern: &str) -> String {
    format!(r#""[^"]*(?:{pattern})[^"]*"\s*:\s*(?:"(?:[^"\\]|\\.)*"|[^\s,}}\]]+)"#)
}

fn name_value(pattern: &str) -> String {
    format!(r"[\w.\-]*(?:{pattern})[\w.\-]*=[^&\s;]*")
}

fn name_line(pattern: &str) -> String {
    format!(r#"[\w.\-]*(?:{pattern})[\w.\-]*:[ \t]+[^\r\n"]*"#)
}

fn compile(pattern: &str, source: &str) -> Result<regex::Regex, AppError> {
    regex::Regex::new(source).map_err(|err| {
        app_error!(
            code = MASK_PATTERN_INVALID,
            format!("mask pattern `{pattern}` is not a valid regex"),
            source = err,
        )
    })
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::logging::ServerLogger;
    use crate::logging::test::default_shipper;
    use crate::logging::test::http_shipper;
    use crate::logging::test::logger;

    fn buffered() -> ServerLogger {
        logger(http_shipper("api", "https://logs.example"))
    }

    #[test]
    fn invalid_mask_pattern_returns_an_exception() {
        let err = ServerLogger::new(default_shipper("api"), vec!["(".to_owned()])
            .err()
            .unwrap();
        assert_eq!(err.code(), "MASK_PATTERN_INVALID");
        assert!(err.message().contains("is not a valid regex"));
    }

    #[test]
    fn record_masks_the_value_of_a_matching_key() {
        let shipper = ServerLogger::new(
            default_shipper("api"),
            vec!["(?i)^(password|token)$".to_owned()],
        )
        .unwrap();
        let mut event = LogEvent::info("login");
        event.extra.insert("password".to_owned(), "hunter2".into());
        event.extra.insert("TOKEN".to_owned(), 1234_u64.into());
        event.extra.insert("user".to_owned(), "alice".into());
        shipper.record(event);
        let stored = shipper.buffered_events().remove(0);
        assert_eq!(stored.extra["password"], serde_json::json!("***"));
        assert_eq!(stored.extra["TOKEN"], serde_json::json!("***"));
        assert_eq!(stored.extra["user"], serde_json::json!("alice"));
    }

    #[test]
    fn record_masks_a_pair_of_a_project_pattern_in_string_values() {
        let shipper = ServerLogger::new(
            default_shipper("api"),
            vec!["(?i)sid".to_owned(), "(?i)otp".to_owned()],
        )
        .unwrap();
        let event = LogEvent::info("POST /login?otp=1")
            .with_context("request_url", "/login?SID=abc&otp=1&page=2")
            .with_extra("note", "user password=a, otp: 123456");
        shipper.record(event);
        let stored = shipper.buffered_events().remove(0);
        assert_eq!(stored.action, "POST /login?otp=1");
        assert_eq!(stored.context["request_url"], "/login?***&***&page=2");
        assert_eq!(stored.extra["note"], "user password=a, ***");
    }

    #[test]
    fn record_keeps_a_pattern_word_that_is_not_in_a_pair() {
        let shipper = buffered();
        let event = LogEvent::info("GET /")
            .with_context("request_url", "/api/tokens/list")
            .with_extra("note", "the password rule and the Cookie banner");
        shipper.record(event);
        let stored = shipper.buffered_events().remove(0);
        assert_eq!(stored.context["request_url"], "/api/tokens/list");
        assert_eq!(
            stored.extra["note"],
            "the password rule and the Cookie banner"
        );
    }

    #[test]
    fn record_without_mask_patterns_keeps_the_text() {
        let shipper = ServerLogger::new(default_shipper("api"), Vec::new()).unwrap();
        let mut event = LogEvent::info("GET /");
        event
            .extra
            .insert("note".to_owned(), "password=hunter2".into());
        shipper.record(event);
        let stored = shipper.buffered_events().remove(0);
        assert_eq!(stored.extra["note"], serde_json::json!("password=hunter2"));
    }

    #[test]
    fn record_masks_a_pair_in_the_error_message_and_keeps_the_other_text() {
        let shipper = buffered();
        let event = LogEvent::error(
            "GET /",
            "password hash failed for /x?token=abc123\n0: ERROR [PASSWORD_HASH_FAILED] failed at src/auth/token.rs:12",
        );
        shipper.record(event);
        let stored = shipper.buffered_events().remove(0);
        assert_eq!(
            stored.error_message.as_deref(),
            Some(
                "password hash failed for /x?***\n0: ERROR [PASSWORD_HASH_FAILED] failed at src/auth/token.rs:12"
            )
        );
    }

    #[test]
    fn default_patterns_mask_the_value_of_a_json_member() {
        let shipper = buffered();
        let mut event = LogEvent::info("POST /login");
        event.extra.insert(
            "body".to_owned(),
            r#"{"user":"a","password":"hun\"ter2","n":{"apiKey": 12345,"page":2}}"#.into(),
        );
        shipper.record(event);
        let stored = shipper.buffered_events().remove(0);
        assert_eq!(
            stored.extra["body"],
            serde_json::json!(r#"{"user":"a",***,"n":{***,"page":2}}"#)
        );
    }

    #[test]
    fn default_patterns_mask_the_value_of_a_name_value_pair() {
        let shipper = buffered();
        let mut event = LogEvent::info("GET /");
        event.context.insert(
            "request_url".to_owned(),
            "/x?a=1&access_token=abc123&page=2&Password=hunter2"
                .to_owned()
                .into(),
        );
        shipper.record(event);
        let stored = shipper.buffered_events().remove(0);
        assert_eq!(stored.context["request_url"], "/x?a=1&***&page=2&***");
    }

    #[test]
    fn default_patterns_mask_the_value_after_a_name_and_a_colon() {
        let shipper = buffered();
        let mut event = LogEvent::info("GET /");
        event.extra.insert(
            "headers".to_owned(),
            "Accept: text/html\nAuthorization: Bearer abc.def\nCookie: a=1; sid=xyz".into(),
        );
        event.extra.insert(
            "note".to_owned(),
            r#"{"msg":"X-Api-Key: abc","id":5}"#.into(),
        );
        shipper.record(event);
        let stored = shipper.buffered_events().remove(0);
        assert_eq!(
            stored.extra["headers"],
            serde_json::json!("Accept: text/html\n***\n***")
        );
        assert_eq!(
            stored.extra["note"],
            serde_json::json!(r#"{"msg":"***","id":5}"#)
        );
    }
}
