use std::time::Duration;

use axum::extract::Request;
use axum::extract::State;
use axum::middleware::Next;
use axum::response::IntoResponse as _;
use axum::response::Response;
use tokio::time::timeout;

use crate::app_error;
use crate::http::error_response;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RequestTimeout(pub Duration);

pub async fn request_timeout(
    State(RequestTimeout(limit)): State<RequestTimeout>,
    request: Request,
    next: Next,
) -> Response {
    match timeout(limit, next.run(request)).await {
        Ok(response) => response,
        Err(_) => {
            app_error!(code = error_response::REQUEST_TIMEOUT, "request timed out").into_response()
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use axum::Router;
    use axum::body::Body;
    use axum::body::to_bytes;
    use axum::http::StatusCode;
    use axum::middleware::from_fn_with_state;
    use axum::routing::get;
    use tokio::time::sleep;
    use tower::ServiceExt as _;

    async fn send(handler_ms: u64) -> Response {
        let router = Router::new()
            .route(
                "/",
                get(move || async move {
                    sleep(Duration::from_millis(handler_ms)).await;
                    "done"
                }),
            )
            .layer(from_fn_with_state(
                RequestTimeout(Duration::from_millis(50)),
                request_timeout,
            ));
        let request = Request::builder().uri("/").body(Body::empty()).unwrap();
        router.oneshot(request).await.unwrap()
    }

    #[tokio::test]
    async fn passes_a_fast_handler() {
        let response = send(0).await;
        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn answers_408_when_the_handler_is_slow() {
        let response = send(2_000).await;
        assert_eq!(response.status(), StatusCode::REQUEST_TIMEOUT);
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        assert_eq!(body, r#"{"message":"request timed out"}"#);
    }
}
