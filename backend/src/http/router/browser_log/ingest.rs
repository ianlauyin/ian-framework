use axum::Json;
use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::http::HeaderMap;
use axum::http::StatusCode;
use axum::middleware::from_fn;
use axum::middleware::from_fn_with_state;
use axum::routing::post;

use crate::app_error;
use crate::app_error::AppError;
use crate::http::error_response;
use crate::http::middleware::RateLimiter;
use crate::http::middleware::rate_limit;
use crate::http::middleware::require_same_origin;
use crate::http::router::browser_log::BrowserLogBatch;
use crate::logging::LogEvent;
use crate::logging::ServerLogger;
use crate::logging::record_event;

const CLIENT_LOG_PATH: &str = "/log";
pub const BODY_LIMIT: usize = 1024 * 1024;
pub const RATE_CAPACITY: u32 = 300;
pub const RATE_REFILL_PER_SEC: f64 = 10.0;
const RATE_PRUNE_AT: usize = 10_000;

pub fn browser_log_ingest_router() -> Result<Router, AppError> {
    let limiter = RateLimiter::new(RATE_CAPACITY, RATE_REFILL_PER_SEC, RATE_PRUNE_AT)?;
    Ok(Router::new().route(
        CLIENT_LOG_PATH,
        post(ingest_browser_log_batch)
            .route_layer(from_fn(require_same_origin))
            .route_layer(from_fn_with_state(limiter, rate_limit))
            .layer(DefaultBodyLimit::max(BODY_LIMIT)),
    ))
}

async fn ingest_browser_log_batch(
    headers: HeaderMap,
    Json(log): Json<BrowserLogBatch>,
) -> Result<StatusCode, AppError> {
    let events = match log.to_server_log_events(&headers) {
        Ok(events) => events,
        Err(error) => {
            record_event(LogEvent::warn("CLIENT_LOG/rejected"));
            return Err(error);
        }
    };
    if let Err(error) = ServerLogger::send_unbuffered(events).await {
        return Err(app_error!(
            code = error_response::BAD_GATEWAY,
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
        let router = browser_log_ingest_router().unwrap();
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
