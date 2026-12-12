use std::sync::OnceLock;

use axum::Json;
use axum::Router;
use axum::routing::get;
use serde::Serialize;

use crate::exception;
use crate::exception::Exception;

static VERSION: OnceLock<String> = OnceLock::new();

pub const VERSION_RANDOM_FAILED: &str = "VERSION_RANDOM_FAILED";

pub fn version_router() -> Router {
    Router::new().route("/version", get(get_version))
}

async fn get_version() -> Result<Json<VersionView>, Exception> {
    let version = if let Some(version) = VERSION.get() {
        version.clone()
    } else {
        let mut bytes = [0_u8; 16];
        getrandom::fill(&mut bytes).map_err(|err| {
            exception!(
                code = VERSION_RANDOM_FAILED,
                "version random source failed",
                source = err
            )
        })?;
        VERSION.get_or_init(|| hex::encode(bytes)).clone()
    };
    Ok(Json(VersionView { version }))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct VersionView {
    version: String,
}

#[cfg(test)]
mod test {
    use super::*;
    use axum::body::Body;
    use axum::body::to_bytes;
    use axum::http::Request;
    use axum::http::StatusCode;
    use tower::ServiceExt as _;

    async fn read_version(router: Router) -> String {
        let response = router
            .oneshot(
                Request::builder()
                    .uri("/version")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.headers()["content-type"], "application/json");
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let body = String::from_utf8(body.to_vec()).unwrap();
        body.strip_prefix("{\"version\":\"")
            .and_then(|rest| rest.strip_suffix("\"}"))
            .unwrap()
            .to_owned()
    }

    #[tokio::test]
    async fn version_stays_the_same_for_the_process() {
        let first = read_version(version_router()).await;
        let second = read_version(version_router()).await;
        assert_eq!(first.len(), 32);
        assert!(first.chars().all(|c| c.is_ascii_hexdigit()));
        assert_eq!(first, second);
    }

    #[tokio::test]
    async fn other_paths_are_not_found() {
        let response = version_router()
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
