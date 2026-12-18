use axum::extract::Request;
use axum::middleware::Next;
use axum::response::IntoResponse as _;
use axum::response::Response;

use crate::app_error;
use crate::http::error_response;
use crate::http::headers::is_same_origin;

pub async fn require_same_origin(request: Request, next: Next) -> Response {
    if !is_same_origin(request.headers()) {
        return app_error!(code = error_response::FORBIDDEN, "cross-origin request")
            .into_response();
    }
    next.run(request).await
}

#[cfg(test)]
mod test {
    use super::*;
    use axum::Router;
    use axum::body::Body;
    use axum::body::to_bytes;
    use axum::http::StatusCode;
    use axum::middleware::from_fn;
    use axum::routing::post;
    use tower::ServiceExt as _;

    fn router() -> Router {
        Router::new()
            .route("/items", post(|| async { StatusCode::NO_CONTENT }))
            .layer(from_fn(require_same_origin))
    }

    async fn send(headers: &[(&str, &str)]) -> Response {
        let mut request = Request::builder().method("POST").uri("/items");
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        router()
            .oneshot(request.body(Body::empty()).unwrap())
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn passes_a_same_origin_request() {
        let response = send(&[("sec-fetch-site", "same-origin")]).await;
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        let response = send(&[("origin", "https://app.example"), ("host", "app.example")]).await;
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
    }

    #[tokio::test]
    async fn rejects_a_cross_origin_request_with_403() {
        for headers in [
            &[("sec-fetch-site", "cross-site")][..],
            &[("sec-fetch-site", "same-site")][..],
            &[("origin", "https://evil.example"), ("host", "app.example")][..],
            &[][..],
        ] {
            let response = send(headers).await;
            assert_eq!(response.status(), StatusCode::FORBIDDEN);
            let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
            assert_eq!(body, r#"{"message":"cross-origin request"}"#);
        }
    }
}
