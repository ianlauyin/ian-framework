use std::fmt;
use std::pin::Pin;
use std::sync::Arc;

use axum::extract::Request;
use axum::extract::State;
use axum::middleware::Next;
use axum::response::IntoResponse as _;
use axum::response::Response;

use crate::app_error;
use crate::http::error_response;
use crate::http::headers::bearer::api_key_matches;
use crate::http::headers::bearer::bearer_token;

#[derive(Clone)]
pub struct ApiKey {
    key: Arc<str>,
    on_reject: Option<OnReject>,
}

impl ApiKey {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into().into(),
            on_reject: None,
        }
    }

    pub fn on_reject<F, Fut>(mut self, on_reject: F) -> Self
    where
        F: Fn(Request) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        self.on_reject = Some(Arc::new(move |request| {
            Box::pin(on_reject(request)) as Pin<Box<dyn Future<Output = ()> + Send>>
        }));
        self
    }
}

impl fmt::Debug for ApiKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApiKey([redacted])")
    }
}

pub async fn require_api_key(State(key): State<ApiKey>, request: Request, next: Next) -> Response {
    let allowed =
        bearer_token(request.headers()).is_some_and(|token| api_key_matches(token, &key.key));
    if !allowed {
        if let Some(on_reject) = &key.on_reject {
            on_reject(request).await;
        }
        return app_error!(code = error_response::UNAUTHORIZED, "unauthorized").into_response();
    }
    next.run(request).await
}

type OnReject = Arc<dyn Fn(Request) -> Pin<Box<dyn Future<Output = ()> + Send>> + Send + Sync>;

#[cfg(test)]
mod test {
    use super::*;
    use axum::Router;
    use axum::body::Body;
    use axum::body::to_bytes;
    use axum::http::StatusCode;
    use axum::middleware::from_fn_with_state;
    use axum::routing::any;
    use std::sync::atomic::AtomicBool;
    use std::sync::atomic::AtomicUsize;
    use std::sync::atomic::Ordering;
    use tokio::task;
    use tower::ServiceExt as _;

    const KEY: &str = "api-key-value";

    #[test]
    fn debug_does_not_show_the_key() {
        assert!(!format!("{:?}", ApiKey::new(KEY)).contains(KEY));
    }

    fn router() -> Router {
        Router::new()
            .fallback(any(|| async { StatusCode::NO_CONTENT }))
            .layer(from_fn_with_state(ApiKey::new(KEY), require_api_key))
    }

    fn request(path: &str, key: Option<&str>) -> Request {
        let mut request = Request::builder().uri(path);
        if let Some(key) = key {
            request = request.header("authorization", format!("Bearer {key}"));
        }
        request.body(Body::empty()).unwrap()
    }

    #[tokio::test]
    async fn passes_a_request_with_the_key() {
        let response = router().oneshot(request("/any", Some(KEY))).await.unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
    }

    #[tokio::test]
    async fn rejects_a_missing_or_wrong_key_with_401() {
        for key in [None, Some("wrong"), Some("")] {
            let response = router().oneshot(request("/any", key)).await.unwrap();
            assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        }
    }

    #[tokio::test]
    async fn rejects_an_empty_configured_key() {
        let router = Router::new()
            .fallback(any(|| async { StatusCode::NO_CONTENT }))
            .layer(from_fn_with_state(ApiKey::new(""), require_api_key));
        let response = router.oneshot(request("/any", Some(""))).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn the_rejection_body_is_json() {
        let response = router().oneshot(request("/any", None)).await.unwrap();
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        assert_eq!(body, r#"{"message":"unauthorized"}"#);
    }

    #[tokio::test]
    async fn calls_on_reject_only_for_a_rejected_request() {
        let calls = Arc::new(AtomicUsize::new(0));
        let counter = Arc::clone(&calls);
        let key = ApiKey::new(KEY).on_reject(move |_: Request| {
            let counter = Arc::clone(&counter);
            async move {
                counter.fetch_add(1, Ordering::SeqCst);
            }
        });
        let router = Router::new()
            .fallback(any(|| async { StatusCode::NO_CONTENT }))
            .layer(from_fn_with_state(key, require_api_key));
        router
            .clone()
            .oneshot(request("/any", Some(KEY)))
            .await
            .unwrap();
        assert_eq!(calls.load(Ordering::SeqCst), 0);
        router.oneshot(request("/any", None)).await.unwrap();
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn awaits_on_reject_before_the_unauthorized_response() {
        let done = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&done);
        let key = ApiKey::new(KEY).on_reject(move |_: Request| {
            let flag = Arc::clone(&flag);
            async move {
                task::yield_now().await;
                flag.store(true, Ordering::SeqCst);
            }
        });
        let router = Router::new()
            .fallback(any(|| async { StatusCode::NO_CONTENT }))
            .layer(from_fn_with_state(key, require_api_key));
        let response = router.oneshot(request("/any", None)).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        assert!(done.load(Ordering::SeqCst));
    }
}
