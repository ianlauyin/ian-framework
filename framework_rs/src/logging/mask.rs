use std::borrow::Cow;

use super::{LogEvent, LogValue};
use crate::exception;
use crate::exception::Exception;

pub const MASK_PATTERN_INVALID: &str = "MASK_PATTERN_INVALID";

pub(super) const MASK: &str = "***";

pub const DEFAULT_MASK_PATTERNS: [&str; 7] = [
    "(?i)password",
    "(?i)passwd",
    "(?i)secret",
    "(?i)token",
    "(?i)authorization",
    "(?i)api[_-]?key",
    "(?i)cookie",
];

pub(super) struct Masks {
    names: Option<regex::Regex>,
    pairs: Vec<regex::Regex>,
}

impl Masks {
    pub(super) fn new(patterns: &[String]) -> Result<Self, Exception> {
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
            *value = LogValue::String(MASK.to_owned());
        } else if let LogValue::String(text) = value {
            self.mask_text(text);
        }
    }

    fn mask_text(&self, text: &mut String) {
        for pair in &self.pairs {
            if let Cow::Owned(masked) = pair.replace_all(text, MASK) {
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

fn compile(pattern: &str, source: &str) -> Result<regex::Regex, Exception> {
    regex::Regex::new(source).map_err(|err| {
        exception!(
            code = MASK_PATTERN_INVALID,
            format!("mask pattern `{pattern}` is not a valid regex"),
            source = err,
        )
    })
}
