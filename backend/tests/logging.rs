mod log_operation;
mod log_shipper;
mod logger;
mod record;

use std::net::TcpListener as StdTcpListener;
use std::sync::Mutex;
use std::sync::Once;
use std::thread;
use std::time::Duration;

use axum::http::StatusCode;
use axum::http::header::CONNECTION;
use axum::http::header::HeaderName;
use axum::routing::post;
use tokio::net::TcpListener;
use tokio::runtime::Builder;
use tokio::time::sleep;

use ian_framework_backend::logging::DEFAULT_REDACTION_PATTERNS;
use ian_framework_backend::logging::HttpLogBatchSender;
use ian_framework_backend::logging::LogBatchRequest;
use ian_framework_backend::logging::LogEvent;
use ian_framework_backend::logging::ServerLogger;

static GLOBAL_LOGGER: Once = Once::new();
static SHIPPED: Mutex<Vec<Vec<LogEvent>>> = Mutex::new(Vec::new());

pub(crate) const REFUSED_ACTION: &str = "refused";

pub(crate) fn http_shipper(app: &'static str, endpoint: &str) -> HttpLogBatchSender {
    HttpLogBatchSender::new(app, endpoint.to_owned(), "APP_KEY").unwrap()
}

pub(crate) fn default_shipper(app: &'static str) -> HttpLogBatchSender {
    http_shipper(app, "https://logs.example")
}

pub(crate) fn default_mask_patterns() -> Vec<String> {
    DEFAULT_REDACTION_PATTERNS
        .iter()
        .map(|pattern| pattern.to_string())
        .collect()
}

pub(crate) fn logger(shipper: HttpLogBatchSender) -> ServerLogger {
    ServerLogger::new(shipper, default_mask_patterns()).unwrap()
}

pub(crate) fn assert_uuid_v7(id: &str) {
    let uuid = uuid::Uuid::parse_str(id).unwrap();
    assert_eq!(uuid.get_version_num(), 7);
}

pub(crate) fn buffered_events(logger: &ServerLogger) -> Vec<LogEvent> {
    logger.buffered_events()
}

pub(crate) fn global_logger() -> &'static ServerLogger {
    GLOBAL_LOGGER.call_once(|| {
        let endpoint = start_mock_log_server();
        let _ = ServerLogger::install_global(logger(http_shipper("my-app", &endpoint)));
    });
    ServerLogger::global().unwrap()
}

pub(crate) async fn wait_for(done: impl Fn() -> bool) {
    for _ in 0..200 {
        if done() {
            return;
        }
        sleep(Duration::from_millis(10)).await;
    }
    panic!("the condition did not become true in 2 seconds");
}

pub(crate) fn shipped_batches(action: &str) -> Vec<Vec<LogEvent>> {
    SHIPPED
        .lock()
        .unwrap()
        .iter()
        .filter(|batch| batch.iter().any(|event| event.action == action))
        .cloned()
        .collect()
}

#[expect(
    clippy::literal_string_with_formatting_args,
    reason = "an axum route pattern"
)]
fn start_mock_log_server() -> String {
    let listener = StdTcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let endpoint = format!("http://{}", listener.local_addr().unwrap());
    thread::spawn(move || {
        let runtime = Builder::new_current_thread().enable_all().build().unwrap();
        runtime.block_on(async move {
            let listener = TcpListener::from_std(listener).unwrap();
            let app = axum::Router::new().route("/log/{app}", post(receive_batch));
            axum::serve(listener, app).await.unwrap();
        });
    });
    endpoint
}

async fn receive_batch(
    axum::Json(log): axum::Json<LogBatchRequest>,
) -> (StatusCode, [(HeaderName, &'static str); 1]) {
    let refused = log
        .events
        .iter()
        .any(|event| event.action == REFUSED_ACTION);
    SHIPPED.lock().unwrap().push(log.events);
    let status = if refused {
        StatusCode::SERVICE_UNAVAILABLE
    } else {
        StatusCode::NO_CONTENT
    };
    (status, [(CONNECTION, "close")])
}
