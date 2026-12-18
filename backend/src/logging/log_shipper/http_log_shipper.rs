use std::fmt;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use reqwest::header::AUTHORIZATION;
use reqwest::header::CONTENT_TYPE;
use reqwest::header::HeaderValue;
use reqwest::redirect::Policy;

use crate::app_error;
use crate::app_error::AppError;
use crate::logging::LogEvent;
use crate::logging::log_shipper::LogBatchSender;
use crate::logging::redaction::REDACTION_TEXT;

pub const API_KEY_HEADER_INVALID: &str = "API_KEY_HEADER_INVALID";
pub const HTTP_CLIENT_BUILD_FAILED: &str = "HTTP_CLIENT_BUILD_FAILED";
pub const LOG_ENCODE_FAILED: &str = "LOG_ENCODE_FAILED";
pub const LOG_SHIP_FAILED: &str = "LOG_SHIP_FAILED";

const SHIP_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Clone)]
pub struct HttpLogBatchSender {
    inner: Arc<Inner>,
}

impl HttpLogBatchSender {
    pub fn new(app: &'static str, endpoint: String, post_api_key: &str) -> Result<Self, AppError> {
        let mut post_api_key =
            HeaderValue::from_str(&format!("Bearer {post_api_key}")).map_err(|err| {
                app_error!(
                    code = API_KEY_HEADER_INVALID,
                    "post API key is not a valid header value",
                    source = err,
                )
            })?;
        post_api_key.set_sensitive(true);
        let http = reqwest::Client::builder()
            .connect_timeout(SHIP_TIMEOUT)
            .timeout(SHIP_TIMEOUT)
            .redirect(Policy::none())
            .build()
            .map_err(|err| {
                app_error!(
                    code = HTTP_CLIENT_BUILD_FAILED,
                    "log shipper HTTP client cannot be built",
                    source = err.without_url(),
                )
            })?;
        tracing::info!(app = %app, "log shipping posts to the log server");
        Ok(Self {
            inner: Arc::new(Inner {
                app,
                endpoint: endpoint.trim_end_matches('/').to_owned(),
                post_api_key,
                http,
            }),
        })
    }

    fn batch_url(&self) -> String {
        format!("{}/log/{}", self.inner.endpoint, self.inner.app)
    }
}

impl LogBatchSender for HttpLogBatchSender {
    fn ship<'a>(
        &'a self,
        events: &'a [LogEvent],
    ) -> Pin<Box<dyn Future<Output = Result<(), AppError>> + Send + 'a>> {
        Box::pin(async move {
            let body = serde_json::to_string(&OutgoingLogBatch { events }).map_err(|err| {
                app_error!(
                    code = LOG_ENCODE_FAILED,
                    "log batch is not json",
                    source = err
                )
            })?;
            let request = self
                .inner
                .http
                .post(self.batch_url())
                .timeout(SHIP_TIMEOUT)
                .header(CONTENT_TYPE, "application/json")
                .header(AUTHORIZATION, self.inner.post_api_key.clone());
            match request.body(body).send().await {
                Ok(response) if response.status().is_success() => Ok(()),
                Ok(_) => Err(app_error!(
                    code = LOG_SHIP_FAILED,
                    "log server refused the batch"
                )),
                Err(err) => Err(app_error!(
                    code = LOG_SHIP_FAILED,
                    "cannot reach the log server",
                    source = err.without_url(),
                )),
            }
        })
    }
}

impl fmt::Debug for HttpLogBatchSender {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HttpLogBatchSender")
            .field("app", &self.inner.app)
            .field("endpoint", &self.inner.endpoint)
            .field("post_api_key", &REDACTION_TEXT)
            .finish_non_exhaustive()
    }
}

struct Inner {
    app: &'static str,
    endpoint: String,
    post_api_key: HeaderValue,
    http: reqwest::Client,
}

#[derive(serde::Serialize)]
struct OutgoingLogBatch<'a> {
    events: &'a [LogEvent],
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn invalid_post_api_key_returns_an_exception() {
        let err = HttpLogBatchSender::new("api", "https://logs.example".to_owned(), "log\u{7f}key")
            .err()
            .unwrap();
        assert_eq!(err.code(), "API_KEY_HEADER_INVALID");
        assert!(err.message().contains("not a valid header value"));
        assert!(!format!("{err:?}").contains("log\u{7f}key"));
    }

    #[test]
    fn debug_hides_the_post_api_key() {
        let debug = format!(
            "{:?}",
            HttpLogBatchSender::new("api", "https://logs.example".to_owned(), "log-post-key")
                .unwrap()
        );
        assert!(!debug.contains("log-post-key"));
        assert!(debug.contains("post_api_key: \"***\""));
    }
}
