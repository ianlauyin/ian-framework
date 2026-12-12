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

use crate::exception::Exception;
use crate::http::headers::client::client_ip;
use crate::http::headers::client::user_agent;
use crate::logging::LogEvent;
use crate::logging::LogValue;
use crate::logging::new_id;
use crate::logging::record;
use crate::logging::request_scope::RequestScope;

pub const CANCELLED: &str = "request was cancelled";

#[derive(Clone, Default)]
pub struct AccessLog {
    fields: Arc<Mutex<Fields>>,
}

impl AccessLog {
    pub fn context(&self, key: impl Into<String>, value: impl Into<LogValue>) {
        self.lock().context.insert(key.into(), value.into());
    }

    pub fn extra(&self, key: impl Into<String>, value: impl Into<LogValue>) {
        self.lock().extra.insert(key.into(), value.into());
    }

    fn lock(&self) -> MutexGuard<'_, Fields> {
        self.fields.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn take(&self) -> Fields {
        mem::take(&mut *self.lock())
    }
}

impl<S: Send + Sync> FromRequestParts<S> for AccessLog {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Infallible> {
        Ok(parts
            .extensions
            .get::<AccessLog>()
            .cloned()
            .unwrap_or_default())
    }
}

pub async fn access_log(mut request: Request, next: Next) -> Response {
    let fields = AccessLog::default();
    let pending = Pending::new(&request, fields.clone());
    let scope = pending.scope.clone();
    request.extensions_mut().insert(fields);
    let mut response = scope.run(next.run(request)).await;
    pending.finish(&mut response);
    response
}

struct Pending {
    started: Instant,
    id: String,
    scope: RequestScope,
    action: String,
    ip: String,
    user_agent: String,
    request_url: String,
    fields: AccessLog,
    recorded: bool,
}

impl Pending {
    fn new(request: &Request, fields: AccessLog) -> Self {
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
            scope: RequestScope::new(&id),
            id,
            action: format!("API/{}:{route}", request.method()),
            ip: client_ip(request.headers()).unwrap_or("-").to_owned(),
            user_agent: user_agent(request.headers()).unwrap_or("-").to_owned(),
            request_url: request_url.to_owned(),
            fields,
            recorded: false,
        }
    }

    fn finish(mut self, response: &mut Response) {
        let status = response.status().as_u16();
        let exception = response.extensions_mut().remove::<Arc<Exception>>();
        let action = mem::take(&mut self.action);
        self.emit(new_event(action, status, exception.as_deref()));
    }

    fn emit(&mut self, mut event: LogEvent) {
        self.recorded = true;
        let Fields { context, extra } = self.fields.take();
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
        record(event.with_latency(self.started.elapsed()));
    }
}

impl Drop for Pending {
    fn drop(&mut self) {
        if self.recorded {
            return;
        }
        let action = mem::take(&mut self.action);
        self.emit(LogEvent::warn_with(action, CANCELLED));
    }
}

#[derive(Default)]
struct Fields {
    context: BTreeMap<String, LogValue>,
    extra: BTreeMap<String, LogValue>,
}

const fn request_path(path: &str) -> &str {
    if path.is_empty() { "-" } else { path }
}

fn new_event(action: String, status: u16, exception: Option<&Exception>) -> LogEvent {
    match (status, exception) {
        (500.., Some(exception)) => LogEvent::error_from(action, exception),
        (500.., None) => LogEvent::error(action, format!("response status {status}")),
        (400.., Some(exception)) => LogEvent::warn_from(action, exception),
        (400.., None) => LogEvent::warn(action),
        _ => LogEvent::info(action),
    }
}
