use axum::Router;
use axum::body::Body;
use axum::extract::Request;
use axum::http::StatusCode;
use axum::middleware::from_fn;
use tower::ServiceExt as _;

use ian_framework_backend::http::middleware::access_log;
use ian_framework_backend::http::router::browser_log::browser_log_ingest_router;
use ian_framework_backend::http::router::browser_log::ingest::BODY_LIMIT;
use ian_framework_backend::http::router::browser_log::ingest::RATE_CAPACITY;
use ian_framework_backend::logging::LogLevel;

use crate::logging::REFUSED_ACTION;
use crate::logging::assert_uuid_v7;
use crate::logging::buffered_events;
use crate::logging::global_logger;
use crate::logging::shipped_batches;
use crate::logging::wait_for;

fn browser_event_fixture(action: &str) -> serde_json::Value {
    serde_json::json!({
        "ts": "2026-10-25T12:00:00Z",
        "id": "client-id",
        "action": action,
        "latencyMs": 5,
        "level": "error",
        "errorMessage": "client failed",
        "context": { "ip": "10.0.0.1", "user_agent": "fake-agent" },
        "extra": { "page": "/home" },
    })
}

fn batch_body(actions: &[&str]) -> Body {
    let events: Vec<_> = actions
        .iter()
        .map(|action| browser_event_fixture(action))
        .collect();
    Body::from(serde_json::json!({ "events": events }).to_string())
}

fn is_buffered(action: &str) -> bool {
    buffered_events(global_logger())
        .iter()
        .any(|event| event.action == action)
}

async fn post_browser_log_batch(headers: &[(&str, &str)], body: Body) -> StatusCode {
    global_logger();
    let mut request = Request::builder()
        .method("POST")
        .uri("/log")
        .header("content-type", "application/json");
    for (name, value) in headers {
        request = request.header(*name, *value);
    }
    browser_log_ingest_router()
        .unwrap()
        .oneshot(request.body(body).unwrap())
        .await
        .unwrap()
        .status()
}

#[tokio::test]
async fn sends_a_same_origin_batch_with_the_request_ip_and_user_agent() {
    let headers = [
        ("sec-fetch-site", "same-origin"),
        ("cf-connecting-ip", "203.0.113.8"),
        ("user-agent", "demo-agent"),
    ];
    let status =
        post_browser_log_batch(&headers, batch_body(&["same-origin", "same-origin-again"])).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    wait_for(|| !shipped_batches("same-origin").is_empty()).await;
    let batches = shipped_batches("same-origin");
    assert_eq!(batches.len(), 1);
    let events = &batches[0];
    assert_eq!(events.len(), 2);
    assert!(!is_buffered("same-origin"));
    let event = &events[0];
    assert_eq!(event.action, "same-origin");
    assert_eq!(event.level, LogLevel::Error);
    assert_eq!(event.context["ip"], "203.0.113.8");
    assert_eq!(event.context["user_agent"], "demo-agent");
    assert_uuid_v7(&event.id);
    assert_eq!(event.elapsed_ms, 5);
    assert_eq!(event.extra["page"], "/home");
}

#[tokio::test]
async fn an_error_event_without_a_message_does_not_reject_the_batch() {
    let mut bad = browser_event_fixture("no-message");
    bad.as_object_mut().unwrap().remove("errorMessage");
    let body =
        serde_json::json!({ "events": [bad, browser_event_fixture("with-message")] }).to_string();
    let headers = [("sec-fetch-site", "same-origin")];
    let status = post_browser_log_batch(&headers, Body::from(body)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    wait_for(|| !shipped_batches("no-message").is_empty()).await;
    let events = shipped_batches("no-message").remove(0);
    assert_eq!(events.len(), 2);
    assert_eq!(events[0].error_message.as_deref(), Some("unknown error"));
    assert_eq!(events[1].error_message.as_deref(), Some("client failed"));
}

#[tokio::test]
async fn a_non_string_error_message_rejects_the_batch() {
    let mut number = browser_event_fixture("number-message");
    number["errorMessage"] = serde_json::json!(123);
    let body = serde_json::json!({ "events": [number, browser_event_fixture("beside-number")] })
        .to_string();
    let headers = [("sec-fetch-site", "same-origin")];
    let status = post_browser_log_batch(&headers, Body::from(body)).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(shipped_batches("beside-number").is_empty());
    assert!(!is_buffered("beside-number"));
}

#[tokio::test]
async fn ignores_every_ip_source_but_cloudflare() {
    let headers = [
        ("sec-fetch-site", "same-origin"),
        ("x-forwarded-for", "203.0.113.8"),
        ("x-real-ip", "203.0.113.9"),
    ];
    let status = post_browser_log_batch(&headers, batch_body(&["ip-sources"])).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    wait_for(|| !shipped_batches("ip-sources").is_empty()).await;
    assert_eq!(shipped_batches("ip-sources")[0][0].context["ip"], "-");
}

#[tokio::test]
async fn rejects_a_request_from_another_site() {
    for site in ["same-site", "cross-site", "none"] {
        let headers = [("sec-fetch-site", site)];
        let status = post_browser_log_batch(&headers, batch_body(&["other-site"])).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
    }
    let headers = [
        ("sec-fetch-site", "cross-site"),
        ("origin", "https://app.example"),
        ("host", "app.example"),
    ];
    let status = post_browser_log_batch(&headers, batch_body(&["other-site"])).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert!(shipped_batches("other-site").is_empty());
    assert!(!is_buffered("other-site"));
}

#[tokio::test]
async fn falls_back_to_origin_and_host() {
    let same = [
        ("origin", "https://App.example:8443"),
        ("host", "app.example:8443"),
    ];
    assert_eq!(
        post_browser_log_batch(&same, batch_body(&["origin-host"])).await,
        StatusCode::NO_CONTENT
    );
    let other = [("origin", "https://evil.example"), ("host", "app.example")];
    assert_eq!(
        post_browser_log_batch(&other, batch_body(&["origin-host"])).await,
        StatusCode::FORBIDDEN
    );
    let null = [("origin", "null"), ("host", "app.example")];
    assert_eq!(
        post_browser_log_batch(&null, batch_body(&["origin-host"])).await,
        StatusCode::FORBIDDEN
    );
    let no_host = [("origin", "https://app.example")];
    assert_eq!(
        post_browser_log_batch(&no_host, batch_body(&["origin-host"])).await,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        post_browser_log_batch(&[], batch_body(&["origin-host"])).await,
        StatusCode::FORBIDDEN
    );
    wait_for(|| !shipped_batches("origin-host").is_empty()).await;
    assert_eq!(shipped_batches("origin-host").len(), 1);
}

#[tokio::test]
async fn rejects_a_bad_body() {
    let headers = [("sec-fetch-site", "same-origin")];
    assert_eq!(
        post_browser_log_batch(&headers, Body::from("not json")).await,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        post_browser_log_batch(&headers, batch_body(&[])).await,
        StatusCode::BAD_REQUEST
    );
    assert!(
        buffered_events(global_logger())
            .iter()
            .any(|event| event.action == "CLIENT_LOG/rejected")
    );
    assert_eq!(
        post_browser_log_batch(
            &headers,
            Body::from(serde_json::json!([browser_event_fixture("bare-array")]).to_string()),
        )
        .await,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(
        post_browser_log_batch(&headers, Body::from(vec![b' '; BODY_LIMIT + 1])).await,
        StatusCode::PAYLOAD_TOO_LARGE
    );
    assert!(shipped_batches("bare-array").is_empty());
    assert!(!is_buffered("bare-array"));
}

#[tokio::test]
async fn returns_bad_gateway_when_the_log_server_refuses_the_batch() {
    let headers = [("sec-fetch-site", "same-origin")];
    let status = post_browser_log_batch(&headers, batch_body(&[REFUSED_ACTION])).await;
    assert_eq!(status, StatusCode::BAD_GATEWAY);
    assert!(!is_buffered(REFUSED_ACTION));
}

#[tokio::test]
async fn sends_client_events_and_buffers_the_request_event() {
    global_logger();
    let router = Router::new()
        .merge(browser_log_ingest_router().unwrap())
        .layer(from_fn(access_log));
    let request = Request::builder()
        .method("POST")
        .uri("/log")
        .header("sec-fetch-site", "same-origin")
        .header("content-type", "application/json")
        .body(batch_body(&["with-access-log"]))
        .unwrap();
    let response = router.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    wait_for(|| !shipped_batches("with-access-log").is_empty()).await;
    let sent = shipped_batches("with-access-log").remove(0);
    assert_eq!(sent.len(), 1);
    assert!(!is_buffered("with-access-log"));
    let request_events: Vec<_> = buffered_events(global_logger())
        .into_iter()
        .filter(|event| event.action == "API/POST:/log")
        .collect();
    assert_eq!(request_events.len(), 1);
}

#[tokio::test]
async fn limits_the_requests_of_one_ip() {
    global_logger();
    let router = browser_log_ingest_router().unwrap();
    let mut accepted = 0;
    let mut limited = false;
    for _ in 0..RATE_CAPACITY * 3 {
        let request = Request::builder()
            .method("POST")
            .uri("/log")
            .header("content-type", "application/json")
            .header("sec-fetch-site", "same-origin")
            .header("cf-connecting-ip", "203.0.113.77")
            .body(batch_body(&["rate-limited"]))
            .unwrap();
        match router.clone().oneshot(request).await.unwrap().status() {
            StatusCode::NO_CONTENT => accepted += 1,
            StatusCode::TOO_MANY_REQUESTS => {
                limited = true;
                break;
            }
            status => panic!("the status {status} is not expected"),
        }
    }
    assert!(limited);
    assert!(accepted >= RATE_CAPACITY);
}
