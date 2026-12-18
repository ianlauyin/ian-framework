use axum::body::Body;
use axum::body::to_bytes;
use axum::extract::Request;
use axum::http::HeaderValue;
use axum::http::StatusCode;
use axum::http::header::COOKIE;
use axum::http::header::SET_COOKIE;
use axum::middleware::from_fn;
use axum::middleware::from_fn_with_state;
use axum::response::IntoResponse;
use axum::response::Response;
use axum::routing::get;
use tower::ServiceExt as _;

use ian_framework_backend::auth::RedisSessionStore;
use ian_framework_backend::auth::Session;
use ian_framework_backend::http::middleware;
use ian_framework_backend::http::middleware::require_session::*;
use ian_framework_backend::logging::LogValue;

use crate::auth::store_or_skip;
use crate::logging;

fn session_test_router(
    store: RedisSessionStore,
    status: StatusCode,
    set_cookie: bool,
) -> axum::Router {
    axum::Router::new()
        .route(
            "/",
            get(move || async move {
                let mut response = IntoResponse::into_response(status);
                if set_cookie {
                    response
                        .headers_mut()
                        .append(SET_COOKIE, HeaderValue::from_static("sid=other"));
                }
                response
            }),
        )
        .layer(from_fn_with_state(store, require_session))
}

fn build_session_request(cookie: Option<&str>) -> Request<Body> {
    let mut request = Request::builder().uri("/");
    if let Some(cookie) = cookie {
        request = request.header(COOKIE, cookie);
    }
    request.body(Body::empty()).unwrap()
}

fn set_cookies(response: &Response) -> Vec<String> {
    response
        .headers()
        .get_all(SET_COOKIE)
        .iter()
        .map(|value| value.to_str().unwrap().to_owned())
        .collect()
}

#[tokio::test]
async fn a_live_session_gets_its_cookie_again() {
    let Some(store) = store_or_skip().await else {
        return;
    };
    let session = store.create("7").await.unwrap();
    let app = session_test_router(store.clone(), StatusCode::OK, false);
    let response = app
        .oneshot(build_session_request(Some(&format!(
            "sid={}",
            session.token
        ))))
        .await
        .unwrap();
    assert_eq!(
        set_cookies(&response),
        vec![store.cookie().set_cookie_header_value(&session.token)]
    );
}

#[tokio::test]
async fn the_handler_gets_the_loaded_session() {
    let Some(store) = store_or_skip().await else {
        return;
    };
    let session = store.create("7").await.unwrap();
    let app = axum::Router::new()
        .route("/", get(|session: Session| async move { session.subject }))
        .layer(from_fn_with_state(store.clone(), require_session));
    let response = app
        .clone()
        .oneshot(build_session_request(Some(&format!(
            "sid={}",
            session.token
        ))))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), 64).await.unwrap();
    assert_eq!(&*body, b"7");

    let response = app.oneshot(build_session_request(None)).await.unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn a_missing_or_unknown_session_is_rejected_before_the_handler() {
    let Some(store) = store_or_skip().await else {
        return;
    };
    let app = session_test_router(store, StatusCode::OK, false);
    let response = app
        .clone()
        .oneshot(build_session_request(None))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    assert!(set_cookies(&response).is_empty());
    let response = app
        .oneshot(build_session_request(Some("sid=missing")))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    assert!(set_cookies(&response).is_empty());
}

#[tokio::test]
async fn no_cookie_is_sent_after_a_401() {
    let Some(store) = store_or_skip().await else {
        return;
    };
    let session = store.create("7").await.unwrap();
    let cookie = format!("sid={}", session.token);
    let app = session_test_router(store, StatusCode::UNAUTHORIZED, false);
    let response = app
        .oneshot(build_session_request(Some(&cookie)))
        .await
        .unwrap();
    assert!(set_cookies(&response).is_empty());
}

#[tokio::test]
async fn a_cookie_set_by_the_handler_is_kept_alone() {
    let Some(store) = store_or_skip().await else {
        return;
    };
    let session = store.create("7").await.unwrap();
    let app = session_test_router(store, StatusCode::OK, true);
    let response = app
        .oneshot(build_session_request(Some(&format!(
            "sid={}",
            session.token
        ))))
        .await
        .unwrap();
    assert_eq!(set_cookies(&response), vec!["sid=other".to_owned()]);
}

#[tokio::test]
async fn the_access_log_gets_the_subject() {
    let Some(store) = store_or_skip().await else {
        return;
    };
    let logger = logging::global_logger();
    let session = store.create("7").await.unwrap();
    let app = session_test_router(store.clone(), StatusCode::OK, false)
        .layer(from_fn(middleware::access_log));
    let request = Request::builder()
        .uri("/?case=subject")
        .header(COOKIE, format!("sid={}", session.token))
        .body(Body::empty())
        .unwrap();
    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let events: Vec<_> = logging::buffered_events(logger)
        .into_iter()
        .filter(|event| {
            event
                .context
                .get("request_url")
                .is_some_and(|url| *url == "/?case=subject")
        })
        .collect();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].context["subject"], "7");
    assert_eq!(
        events[0].extra.get("redis_count"),
        Some(&LogValue::from(2_u64))
    );
    store.revoke_subject_sessions("7").await.unwrap();
}
