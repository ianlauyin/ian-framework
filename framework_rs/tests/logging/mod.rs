mod event;
mod log_shipper;
mod logger;
mod mask;
mod record;
mod with_log;

use std::net::TcpListener as StdTcpListener;
use std::sync::{Mutex, Once};
use std::thread;
use std::time::Duration;

use axum::http::StatusCode;
use axum::http::header::{CONNECTION, HeaderName};
use axum::routing::post;
use tokio::net::TcpListener;
use tokio::runtime::Builder;
use tokio::time::sleep;

use ian_framework_rs::http::router::ClientLogEvent;
use ian_framework_rs::logging::{
    DEFAULT_MASK_PATTERNS, HttpLogShipper, LogEvent, LogRequest, Logger,
};
use ian_framework_rs::mutex;

static GLOBAL_LOGGER: Once = Once::new();
static SHIPPED: Mutex<Vec<Vec<LogEvent>>> = Mutex::new(Vec::new());

pub(crate) const REFUSED_ACTION: &str = "refused";

pub(crate) fn http_shipper(app: &'static str, endpoint: &str) -> HttpLogShipper {
    HttpLogShipper::new(app, endpoint.to_owned(), "APP_KEY").unwrap()
}

pub(crate) fn default_shipper(app: &'static str) -> HttpLogShipper {
    http_shipper(app, "https://logs.example")
}

pub(crate) fn default_mask_patterns() -> Vec<String> {
    DEFAULT_MASK_PATTERNS
        .iter()
        .map(|pattern| pattern.to_string())
        .collect()
}

pub(crate) fn logger(shipper: HttpLogShipper) -> Logger {
    Logger::new(shipper, default_mask_patterns()).unwrap()
}

pub(crate) fn client_log_event(event: &LogEvent) -> ClientLogEvent {
    let mut wire = serde_json::to_value(event).unwrap();
    let fields = wire.as_object_mut().unwrap();
    for (snake, camel) in [
        ("latency_ms", "latencyMs"),
        ("error_message", "errorMessage"),
    ] {
        if let Some(value) = fields.remove(snake) {
            fields.insert(camel.to_owned(), value);
        }
    }
    serde_json::from_value(wire).unwrap()
}

pub(crate) fn assert_uuid_v7(id: &str) {
    let uuid = uuid::Uuid::parse_str(id).unwrap();
    assert_eq!(uuid.get_version_num(), 7);
}

pub(crate) fn buffered_events(logger: &Logger) -> Vec<LogEvent> {
    logger.lock_buffer().events.iter().cloned().collect()
}

pub(crate) fn global_logger() -> &'static Logger {
    GLOBAL_LOGGER.call_once(|| {
        let endpoint = start_log_server();
        let _ = Logger::init(logger(http_shipper("my-app", &endpoint)));
    });
    Logger::get().unwrap()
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
    mutex::lock(&SHIPPED)
        .iter()
        .filter(|batch| batch.iter().any(|event| event.action == action))
        .cloned()
        .collect()
}

#[expect(
    clippy::literal_string_with_formatting_args,
    reason = "an axum route pattern"
)]
fn start_log_server() -> String {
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
    axum::Json(log): axum::Json<LogRequest>,
) -> (StatusCode, [(HeaderName, &'static str); 1]) {
    let refused = log
        .events
        .iter()
        .any(|event| event.action == REFUSED_ACTION);
    mutex::lock(&SHIPPED).push(log.events);
    let status = if refused {
        StatusCode::SERVICE_UNAVAILABLE
    } else {
        StatusCode::NO_CONTENT
    };
    (status, [(CONNECTION, "close")])
}
