use axum::Json;
use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::http::HeaderMap;
use axum::http::StatusCode;
use axum::middleware::from_fn;
use axum::middleware::from_fn_with_state;
use axum::routing::post;

use crate::exception;
use crate::exception::Exception;
use crate::http::error_code;
use crate::http::middleware::RateLimiter;
use crate::http::middleware::rate_limit;
use crate::http::middleware::require_same_origin;
use crate::http::router::client_log::ClientLog;
use crate::logging::LogEvent;
use crate::logging::Logger;
use crate::logging::record;

const CLIENT_LOG_PATH: &str = "/log";
pub const BODY_LIMIT: usize = 1024 * 1024;
pub const RATE_CAPACITY: u32 = 300;
pub const RATE_REFILL_PER_SEC: f64 = 10.0;
const RATE_PRUNE_AT: usize = 10_000;

pub fn client_log_router() -> Result<Router, Exception> {
    let limiter = RateLimiter::new(RATE_CAPACITY, RATE_REFILL_PER_SEC, RATE_PRUNE_AT)?;
    Ok(Router::new().route(
        CLIENT_LOG_PATH,
        post(receive)
            .route_layer(from_fn(require_same_origin))
            .route_layer(from_fn_with_state(limiter, rate_limit))
            .layer(DefaultBodyLimit::max(BODY_LIMIT)),
    ))
}

async fn receive(headers: HeaderMap, Json(log): Json<ClientLog>) -> Result<StatusCode, Exception> {
    let events = match log.log_events(&headers) {
        Ok(events) => events,
        Err(error) => {
            record(LogEvent::warn("CLIENT_LOG/rejected"));
            return Err(error);
        }
    };
    if let Err(error) = Logger::direct_send(events).await {
        return Err(exception!(
            code = error_code::BAD_GATEWAY,
            "log server refused the batch",
            source = error,
        ));
    }
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod test {
    use super::*;
    use axum::body::Body;
    use axum::extract::Request;
    use tower::ServiceExt as _;

    #[tokio::test]
    async fn other_methods_and_paths_are_not_accepted() {
        let router = client_log_router().unwrap();
        let get = Request::builder().uri("/log").body(Body::empty()).unwrap();
        let response = router.clone().oneshot(get).await.unwrap();
        assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
        let other = Request::builder()
            .method("POST")
            .uri("/other")
            .body(Body::empty())
            .unwrap();
        let response = router.oneshot(other).await.unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }
}
