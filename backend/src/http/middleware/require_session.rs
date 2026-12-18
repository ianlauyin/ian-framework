use axum::extract::Request;
use axum::extract::State;
use axum::http::HeaderValue;
use axum::http::StatusCode;
use axum::http::header;
use axum::middleware::Next;
use axum::response::IntoResponse as _;
use axum::response::Response;
use std::fmt::Display;
use std::str::FromStr;

use crate::app_error;
use crate::auth::RedisSessionStore;
use crate::http::error_response;
use crate::http::headers::has_set_cookie;
use crate::http::middleware::RequestLogFields;

pub async fn require_session<T: FromStr + Display + Clone + Send + Sync + 'static>(
    State(store): State<RedisSessionStore<T>>,
    mut request: Request,
    next: Next,
) -> Response {
    let Some(token) = store.cookie().read(request.headers()) else {
        return unauthorized();
    };
    let session = match store.load_and_refresh_session(token).await {
        Ok(Some(session)) => session,
        Ok(None) => return unauthorized(),
        Err(err) => return err.into_response(),
    };
    if let Some(log) = request.extensions().get::<RequestLogFields>() {
        log.set_context_field("subject", session.subject.to_string());
    }
    request.extensions_mut().insert(session.clone());
    let mut response = next.run(request).await;
    let keep = response.status() == StatusCode::UNAUTHORIZED
        || has_set_cookie(response.headers(), store.cookie().name());
    if !keep
        && let Ok(value) =
            HeaderValue::from_str(&store.cookie().set_cookie_header_value(&session.token))
    {
        response.headers_mut().append(header::SET_COOKIE, value);
    }
    response
}

fn unauthorized() -> Response {
    app_error!(code = error_response::UNAUTHORIZED, "unauthorized").into_response()
}
