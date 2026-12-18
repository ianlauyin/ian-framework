use std::collections::BTreeMap;
use std::convert::Infallible;
use std::mem;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::MutexGuard;
use std::sync::PoisonError;
use std::time::Instant;

use axum::extract::FromRequestParts;
use axum::extract::MatchedPath;
use axum::extract::Request;
use axum::http::request::Parts;
use axum::middleware::Next;
use axum::response::Response;

use crate::app_error::AppError;
use crate::http::headers::client_metadata::cloudflare_client_ip;
use crate::http::headers::client_metadata::user_agent;
use crate::logging::LogEvent;
use crate::logging::LogValue;
use crate::logging::new_id;
use crate::logging::record_event;
use crate::logging::request_scope::RequestOperationLog;

pub const CANCELLED: &str = "request was cancelled";

#[derive(Clone, Default)]
pub struct RequestLogFields {
    fields: Arc<Mutex<AccessLogFieldMaps>>,
}

impl RequestLogFields {
    pub fn set_context_field(&self, key: impl Into<String>, value: impl Into<LogValue>) {
        self.lock().context.insert(key.into(), value.into());
    }

    pub fn set_extra_field(&self, key: impl Into<String>, value: impl Into<LogValue>) {
        self.lock().extra.insert(key.into(), value.into());
    }

    fn lock(&self) -> MutexGuard<'_, AccessLogFieldMaps> {
        self.fields.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn take(&self) -> AccessLogFieldMaps {
        mem::take(&mut *self.lock())
    }
}

impl<S: Send + Sync> FromRequestParts<S> for RequestLogFields {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Infallible> {
        Ok(parts
            .extensions
            .get::<RequestLogFields>()
            .cloned()
            .unwrap_or_default())
    }
}

pub async fn access_log(mut request: Request, next: Next) -> Response {
    let fields = RequestLogFields::default();
    let pending = PendingAccessLog::new(&request, fields.clone());
    let scope = pending.scope.clone();
    request.extensions_mut().insert(fields);
    let mut response = scope.run(next.run(request)).await;
    pending.finish(&mut response);
    response
}

struct PendingAccessLog {
    started: Instant,
    id: String,
    scope: RequestOperationLog,
    action: String,
    ip: String,
    user_agent: String,
    request_url: String,
    fields: RequestLogFields,
    recorded: bool,
}

impl PendingAccessLog {
    fn new(request: &Request, fields: RequestLogFields) -> Self {
        let path = request_path(request.uri().path());
        let route = request
            .extensions()
            .get::<MatchedPath>()
            .map_or(path, MatchedPath::as_str);
        let request_url = request
            .uri()
            .path_and_query()
            .map_or(path, |url| url.as_str());
        let id = new_id();
        Self {
            started: Instant::now(),
            scope: RequestOperationLog::new(&id),
            id,
            action: format!("API/{}:{route}", request.method()),
            ip: cloudflare_client_ip(request.headers())
                .unwrap_or("-")
                .to_owned(),
            user_agent: user_agent(request.headers()).unwrap_or("-").to_owned(),
            request_url: request_url.to_owned(),
            fields,
            recorded: false,
        }
    }

    fn finish(mut self, response: &mut Response) {
        let status = response.status().as_u16();
        let app_error = response.extensions_mut().remove::<Arc<AppError>>();
        let action = mem::take(&mut self.action);
        self.emit(build_access_log_event(action, status, app_error.as_deref()));
    }

    fn emit(&mut self, mut event: LogEvent) {
        self.recorded = true;
        let AccessLogFieldMaps { context, extra } = self.fields.take();
        event.id = mem::take(&mut self.id);
        event.context = context;
        event.extra = extra;
        self.scope.write_totals(&mut event.extra);
        let reserved = [
            ("ip", &mut self.ip),
            ("user_agent", &mut self.user_agent),
            ("request_url", &mut self.request_url),
        ];
        for (key, value) in reserved {
            event
                .context
                .insert(key.to_owned(), mem::take(value).into());
        }
        record_event(event.with_latency(self.started.elapsed()));
    }
}

impl Drop for PendingAccessLog {
    fn drop(&mut self) {
        if self.recorded {
            return;
        }
        let action = mem::take(&mut self.action);
        self.emit(LogEvent::warn_with_message(action, CANCELLED));
    }
}

#[derive(Default)]
struct AccessLogFieldMaps {
    context: BTreeMap<String, LogValue>,
    extra: BTreeMap<String, LogValue>,
}

const fn request_path(path: &str) -> &str {
    if path.is_empty() { "-" } else { path }
}

fn build_access_log_event(action: String, status: u16, app_error: Option<&AppError>) -> LogEvent {
    match (status, app_error) {
        (500.., Some(app_error)) => LogEvent::error_from_error(action, app_error),
        (500.., None) => LogEvent::error(action, format!("response status {status}")),
        (400.., Some(app_error)) => LogEvent::warn_from_error(action, app_error),
        (400.., None) => LogEvent::warn(action),
        _ => LogEvent::info(action),
    }
}
