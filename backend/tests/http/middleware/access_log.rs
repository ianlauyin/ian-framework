use std::future;
use std::net::SocketAddr;
use std::time::Duration;

use axum::body::Body;
use axum::body::to_bytes;
use axum::extract::ConnectInfo;
use axum::extract::Path;
use axum::extract::Request;
use axum::http::StatusCode;
use axum::middleware::from_fn;
use axum::response::Response;
use axum::routing::get;
use axum::routing::post;
use tokio::time::timeout;
use tower::ServiceExt as _;

use ian_framework_backend::app_error;
use ian_framework_backend::app_error::AppError;
use ian_framework_backend::http::error_response;
use ian_framework_backend::http::middleware::access_log::*;
use ian_framework_backend::logging::LogEvent;
use ian_framework_backend::logging::LogLevel;

use crate::logging::assert_uuid_v7;
use crate::logging::buffered_events;
use crate::logging::global_logger;

async fn status_from_path(Path(code): Path<u16>) -> StatusCode {
    StatusCode::from_u16(code).unwrap_or(StatusCode::BAD_REQUEST)
}

async fn echo(body: String) -> String {
    body
}

async fn enrich(log: RequestLogFields) -> StatusCode {
    log.set_context_field("user_id", "u-1");
    log.set_context_field("ip", "198.51.100.1");
    log.set_extra_field("order_id", "o-1");
    log.set_extra_field("count", 2_u64);
    StatusCode::CONFLICT
}

async fn hidden_error() -> Result<(), AppError> {
    Err(app_error!(
        code = "MY_CODE",
        "db down",
        source = app_error!(code = "DB_ERROR", "secret detail"),
    ))
}

async fn client_error() -> Result<(), AppError> {
    Err(app_error!(
        code = error_response::NOT_FOUND,
        "job not found"
    ))
}

fn access_log_test_router() -> axum::Router {
    global_logger();
    axum::Router::new()
        .route("/status/{code}", get(status_from_path))
        .route("/echo", post(echo))
        .route("/enrich", get(enrich))
        .route("/hidden-error", get(hidden_error))
        .route("/client-error", get(client_error))
        .layer(from_fn(access_log))
}

fn recorded(request_url: &str) -> LogEvent {
    let mut events: Vec<_> = buffered_events(global_logger())
        .into_iter()
        .filter(|event| {
            event
                .context
                .get("request_url")
                .is_some_and(|url| *url == request_url)
        })
        .collect();
    assert_eq!(events.len(), 1);
    events.remove(0)
}

async fn read_response_text(response: Response) -> String {
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    String::from_utf8(bytes.to_vec()).unwrap()
}

async fn post_body(uri: &str, content_type: &str, body: String) -> (StatusCode, String) {
    let response = access_log_test_router()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(uri)
                .header("content-type", content_type)
                .header("content-length", body.len())
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}

async fn send(app: axum::Router, uri: &str) -> Response {
    app.oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
        .await
        .unwrap()
}

#[tokio::test]
async fn middleware_records_the_request_schema() {
    let response = access_log_test_router()
        .oneshot(
            Request::builder()
                .uri("/status/204?token=secret")
                .header("x-request-id", "req-1")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    assert!(response.headers().get("x-request-id").is_none());
    let event = recorded("/status/204?***");
    assert_uuid_v7(&event.id);
    assert_eq!(event.action, "API/GET:/status/{code}");
    assert_eq!(event.context["ip"], "-");
    assert_eq!(event.context["user_agent"], "-");
    assert_eq!(event.level, LogLevel::Info);
    let json = serde_json::to_string(&event).unwrap();
    let value: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert!(value.get("app").is_none());
    assert!(value.get("project").is_none());
    assert_uuid_v7(value["id"].as_str().unwrap());
    assert_eq!(value["action"], "API/GET:/status/{code}");
    assert!(!json.contains("req-1"));
    assert!(value.get("request").is_none());
    assert_eq!(value["extra"], serde_json::json!({}));
    assert_eq!(value["context"]["request_url"], "/status/204?***");
}

#[tokio::test]
async fn middleware_logs_the_request_url_with_its_query() {
    send(access_log_test_router(), "/status/200?a=1&b=x%20y&flag").await;
    let event = recorded("/status/200?a=1&b=x%20y&flag");
    assert!(!event.extra.contains_key("query"));
}

#[tokio::test]
async fn middleware_does_not_log_the_body_and_keeps_it() {
    let body = serde_json::json!({"name": "alice", "age": 3}).to_string();
    let (status, echoed) = post_body("/echo?x=1", "application/json", body.clone()).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(echoed, body);
    let event = recorded("/echo?x=1");
    assert_eq!(event.action, "API/POST:/echo");
    assert!(event.extra.is_empty());
}

#[tokio::test]
async fn handler_adds_context_and_extra_to_the_event() {
    let response = send(access_log_test_router(), "/enrich").await;
    assert_eq!(response.status(), StatusCode::CONFLICT);
    let event = recorded("/enrich");
    assert_eq!(event.level, LogLevel::Warn);
    assert_eq!(event.context["user_id"], "u-1");
    assert_eq!(event.context["ip"], "-");
    assert_eq!(event.extra["order_id"], "o-1");
    assert_eq!(event.extra["count"], serde_json::json!(2));
}

#[tokio::test]
async fn handler_without_the_middleware_still_runs() {
    let router = axum::Router::new().route("/enrich", get(enrich));
    assert_eq!(send(router, "/enrich").await.status(), StatusCode::CONFLICT);
}

#[tokio::test]
async fn middleware_masks_the_request_url() {
    send(access_log_test_router(), "/status/200?token=abc&page=2").await;
    recorded("/status/200?***&page=2");
}

#[tokio::test]
async fn middleware_levels_follow_the_status() {
    let router = access_log_test_router();
    assert_eq!(
        send(router.clone(), "/status/404?case=levels")
            .await
            .status(),
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        send(router, "/status/503?case=levels").await.status(),
        StatusCode::SERVICE_UNAVAILABLE
    );
    assert_eq!(recorded("/status/404?case=levels").level, LogLevel::Warn);
    assert_eq!(recorded("/status/503?case=levels").level, LogLevel::Error);
}

#[tokio::test]
async fn a_hidden_exception_logs_its_trace_and_not_to_the_client() {
    let response = send(access_log_test_router(), "/hidden-error").await;
    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(
        read_response_text(response).await,
        r#"{"message":"internal server error"}"#
    );
    let event = recorded("/hidden-error");
    assert_eq!(event.level, LogLevel::Error);
    let message = event.error_message.as_deref().unwrap();
    assert!(message.starts_with("db down\n0: ERROR [MY_CODE] db down at "));
    assert!(message.contains("\n1: ERROR [DB_ERROR] secret detail at "));
}

#[tokio::test]
async fn a_client_exception_logs_a_warn_with_its_message() {
    let response = send(access_log_test_router(), "/client-error").await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    let event = recorded("/client-error");
    assert_eq!(event.level, LogLevel::Warn);
    let message = event.error_message.as_deref().unwrap();
    assert!(message.starts_with("job not found\n0: ERROR [NOT_FOUND] job not found at "));
}

#[tokio::test]
async fn a_status_without_an_exception_keeps_the_status_message() {
    send(access_log_test_router(), "/status/503").await;
    let event = recorded("/status/503");
    assert_eq!(event.error_message.as_deref(), Some("response status 503"));
}

#[tokio::test]
async fn middleware_reads_ip_and_user_agent() {
    let response = access_log_test_router()
        .oneshot(
            Request::builder()
                .uri("/status/200?case=cloudflare")
                .header("cf-connecting-ip", " 203.0.113.9 ")
                .header("x-forwarded-for", "203.0.113.8, 10.0.0.1")
                .header("x-real-ip", "198.51.100.4")
                .header("user-agent", " demo-agent ")
                .extension(ConnectInfo(SocketAddr::from(([192, 0, 2, 10], 443))))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let event = recorded("/status/200?case=cloudflare");
    assert_eq!(event.context["ip"], "203.0.113.9");
    assert_eq!(event.context["user_agent"], "demo-agent");
    assert_eq!(event.action, "API/GET:/status/{code}");
}

#[tokio::test]
async fn middleware_ignores_every_source_but_cloudflare() {
    access_log_test_router()
        .oneshot(
            Request::builder()
                .uri("/status/200?case=other-sources")
                .header("x-forwarded-for", "203.0.113.8, 10.0.0.1")
                .header("x-real-ip", "198.51.100.4")
                .extension(ConnectInfo(SocketAddr::from(([192, 0, 2, 10], 443))))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let event = recorded("/status/200?case=other-sources");
    assert_eq!(event.context["ip"], "-");
    assert_eq!(event.context["user_agent"], "-");
}

#[tokio::test]
async fn a_path_that_no_route_matches_is_the_action() {
    let response = send(access_log_test_router(), "/no-route?case=unmatched").await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    let event = recorded("/no-route?case=unmatched");
    assert_eq!(event.action, "API/GET:/no-route");
}

#[tokio::test]
async fn a_cancelled_request_is_recorded_as_a_warning() {
    global_logger();
    let app = axum::Router::new()
        .route(
            "/slow/{id}",
            get(|log: RequestLogFields| async move {
                log.set_extra_field("step", "started");
                future::pending::<()>().await;
            }),
        )
        .layer(from_fn(access_log));
    let request = send(app, "/slow/7?case=cancelled");
    let cancelled = timeout(Duration::from_millis(50), request).await;
    cancelled.unwrap_err();
    let event = recorded("/slow/7?case=cancelled");
    assert_eq!(event.action, "API/GET:/slow/{id}");
    assert_eq!(event.level, LogLevel::Warn);
    assert_eq!(event.error_message.as_deref(), Some(CANCELLED));
    assert_eq!(event.extra["step"], "started");
    assert_eq!(event.context["ip"], "-");
}

#[cfg(feature = "db")]
#[tokio::test]
async fn each_db_op_in_a_request_writes_a_linked_event_and_adds_to_the_totals() {
    use ian_framework_backend::db;
    use ian_framework_backend::db::Condition;
    use ian_framework_backend::db::DB_INVALID_QUERY;
    use ian_framework_backend::db::PgPoolOptions;
    use ian_framework_backend::db::PostgresPool;
    use ian_framework_backend::db::TableModel;
    use ian_framework_backend::logging::LogValue;

    #[derive(TableModel)]
    #[model(table = "scope_test_rows")]
    struct Row {
        #[model(pk)]
        id: i64,
    }

    global_logger();
    let pool = PgPoolOptions::new()
        .connect_lazy("postgres://postgres:postgres@127.0.0.1:1/postgres")
        .unwrap();
    let db = PostgresPool::from_pool(pool);

    let ok_db = db.clone();
    let err_db = db.clone();
    let app = axum::Router::new()
        .route(
            "/db-ok",
            get(move || {
                let db = ok_db.clone();
                async move {
                    let rows: &[Row] = &[];
                    let _ = db::insert_batch!(&db, rows).await;
                    StatusCode::OK
                }
            }),
        )
        .route(
            "/db-err",
            get(move || {
                let db = err_db.clone();
                async move {
                    let empty: Vec<Condition<'_, Row>> = Vec::new();
                    db::delete!(&db, empty).await.map(|_| StatusCode::OK)
                }
            }),
        )
        .layer(from_fn(access_log));

    let response = send(app.clone(), "/db-ok?case=scope-ok").await;
    assert_eq!(response.status(), StatusCode::OK);
    let ok_event = recorded("/db-ok?case=scope-ok");
    assert_eq!(ok_event.extra.get("db_count"), Some(&LogValue::from(1_u64)));
    assert!(ok_event.extra.contains_key("db_ms"));
    let ok_op_events: Vec<_> = buffered_events(global_logger())
        .into_iter()
        .filter(|event| {
            event
                .context
                .get("request_id")
                .is_some_and(|id| *id == ok_event.id.as_str())
        })
        .collect();
    assert_eq!(ok_op_events.len(), 1);
    assert_eq!(ok_op_events[0].action, "DB/insert_batch");
    assert_eq!(ok_op_events[0].level, LogLevel::Info);
    assert_eq!(
        ok_op_events[0].extra.get("table"),
        Some(&LogValue::from("scope_test_rows"))
    );

    let response = send(app, "/db-err?case=scope-err").await;
    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    let err_event = recorded("/db-err?case=scope-err");
    assert_eq!(
        err_event.extra.get("db_count"),
        Some(&LogValue::from(1_u64))
    );
    assert!(err_event.extra.contains_key("db_ms"));
    assert!(
        err_event
            .error_message
            .as_deref()
            .is_some_and(|msg| msg.contains(DB_INVALID_QUERY))
    );
    let err_op_events: Vec<_> = buffered_events(global_logger())
        .into_iter()
        .filter(|event| {
            event
                .context
                .get("request_id")
                .is_some_and(|id| *id == err_event.id.as_str())
        })
        .collect();
    assert_eq!(err_op_events.len(), 1);
    assert_eq!(err_op_events[0].action, "DB/delete");
    assert_eq!(err_op_events[0].level, LogLevel::Error);
    assert_eq!(
        err_op_events[0].error_message.as_deref(),
        Some(DB_INVALID_QUERY)
    );
    assert_eq!(
        err_op_events[0].extra.get("table"),
        Some(&LogValue::from("scope_test_rows"))
    );
}
