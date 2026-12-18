use axum::Json;
use axum::Router;
use axum::routing::get;
use serde::Serialize;

pub fn health_router() -> Router {
    Router::new().route("/health", get(get_health))
}

async fn get_health() -> Json<HealthView> {
    Json(HealthView { ok: true })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct HealthView {
    ok: bool,
}

#[cfg(test)]
mod test {
    use super::*;
    use axum::body::Body;
    use axum::body::to_bytes;
    use axum::http::Request;
    use axum::http::StatusCode;
    use tower::ServiceExt as _;

    #[tokio::test]
    async fn health_is_ok() {
        let response = health_router()
            .oneshot(
                Request::builder()
                    .uri("/health")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.headers()["content-type"], "application/json");
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        assert_eq!(body.as_ref(), br#"{"ok":true}"#);
    }

    #[tokio::test]
    async fn other_paths_are_not_found() {
        let response = health_router()
            .oneshot(
                Request::builder()
                    .uri("/other")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }
}
