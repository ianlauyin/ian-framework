use std::time::Duration;

use tokio::time::sleep;

use ian_framework_rs::exception;
use ian_framework_rs::exception::Exception;
use ian_framework_rs::logging::*;

use crate::logging::{buffered_events, global_logger};

#[tokio::test]
async fn it_returns_the_output_and_records_the_event_with_the_latency() {
    let logger = global_logger();
    let output = with_log(
        async {
            sleep(Duration::from_millis(20)).await;
            7
        },
        |output| {
            let mut event = LogEvent::info("with-log/records");
            event.latency_ms = 999_999;
            event
                .extra
                .insert("output".to_owned(), (*output as u64).into());
            event
        },
    )
    .await;
    assert_eq!(output, 7);
    let events: Vec<_> = buffered_events(logger)
        .into_iter()
        .filter(|event| event.action == "with-log/records")
        .collect();
    assert_eq!(events.len(), 1);
    assert!((20..999_999).contains(&events[0].latency_ms));
    assert_eq!(events[0].extra.get("output"), Some(&LogValue::from(7_u64)));
}

#[test]
fn op_event_level_follows_the_result_and_the_latency() {
    let slow = Duration::from_millis(100);
    let ok: Result<u8, Exception> = Ok(1);
    let event = op_event("DB/select_one", &ok, Duration::from_millis(99), slow);
    assert_eq!(event.action, "DB/select_one");
    assert_eq!(event.level, LogLevel::Info);
    assert_eq!(event.latency_ms, 99);
    assert_eq!(event.error_message, None);

    let event = op_event("DB/select_one", &ok, slow, slow);
    assert_eq!(event.level, LogLevel::Warn);
    assert_eq!(event.latency_ms, 100);
    assert_eq!(event.error_message, None);

    let failed: Result<u8, Exception> = Err(exception!(code = "DB_UNIQUE", "insert row failed"));
    let event = op_event("DB/insert", &failed, Duration::from_secs(1), slow);
    assert_eq!(event.level, LogLevel::Error);
    let message = event.error_message.unwrap();
    assert!(message.contains("DB_UNIQUE"));
    assert!(message.contains("insert row failed"));
}
