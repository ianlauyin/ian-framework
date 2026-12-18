use std::time::Duration;

use axum::Router;
use axum::extract::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::post;
use tokio::net::TcpListener;
use tokio::sync::mpsc;
use tokio::sync::mpsc::UnboundedSender;
use tokio::time::timeout;

use ian_framework_backend::logging::HttpLogBatchSender;
use ian_framework_backend::logging::LogBatchRequest;
use ian_framework_backend::logging::LogLevel;
use ian_framework_backend::logging::ServerLogger;
use ian_framework_backend::shutdown::ShutdownSignal;

#[tokio::test]
async fn first_trigger_ships_one_shutdown_event() {
    let (tx, mut rx) = mpsc::unbounded_channel();
    let app = Router::new()
        .route(
            "/log/api",
            post(
                |State(tx): State<UnboundedSender<LogBatchRequest>>,
                 Json(batch): Json<LogBatchRequest>| async move {
                    tx.send(batch).unwrap();
                    StatusCode::NO_CONTENT
                },
            ),
        )
        .with_state(tx);
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let endpoint = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });

    let logger = ServerLogger::new(
        HttpLogBatchSender::new("api", endpoint, "test-key").unwrap(),
        vec![],
    )
    .unwrap();
    ServerLogger::install_global(logger.clone()).unwrap();
    let shutdown = ShutdownSignal::new();
    let ship_task = logger.spawn_log_delivery_loop(shutdown.clone());
    shutdown.request_shutdown();
    shutdown.clone().request_shutdown();

    timeout(Duration::from_secs(2), ship_task)
        .await
        .unwrap()
        .unwrap();
    let events = rx.try_recv().unwrap().events;
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].action, "SHUTDOWN/started");
    assert_eq!(events[0].level, LogLevel::Info);
    rx.try_recv().unwrap_err();
    assert_eq!(logger.buffered_len(), 0);
}
