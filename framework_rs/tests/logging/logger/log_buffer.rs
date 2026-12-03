use ian_framework_rs::logging::{CAPACITY, CAPACITY_WARN_NOTE, LogEvent, LogLevel, Logger};

use crate::logging;
use crate::logging::{buffered_events, default_shipper};

const LIMIT: usize = CAPACITY / 5 * 4;

fn test_logger() -> Logger {
    Logger::new(default_shipper("log-buffer"), Vec::new()).unwrap()
}

fn fill(logger: &Logger, count: usize) {
    for index in 0..count {
        logger.record(LogEvent::info(index.to_string()));
    }
}

fn warn_count(logger: &Logger) -> usize {
    buffered_events(logger)
        .iter()
        .filter(|event| event.action == CAPACITY_WARN_NOTE)
        .count()
}

#[test]
fn push_drops_the_oldest_event_when_full() {
    let logger = test_logger();
    fill(&logger, CAPACITY + 5);
    assert_eq!(logger.buffered_len(), CAPACITY);
    assert_ne!(buffered_events(&logger)[0].action, "0");
}

#[test]
fn push_inserts_one_capacity_warning_at_80_percent() {
    let logger = test_logger();
    fill(&logger, LIMIT - 1);
    assert_eq!(logger.buffered_len(), LIMIT - 1);
    assert_eq!(warn_count(&logger), 0);
    let before = chrono::Utc::now();
    logger.record(LogEvent::info("crossing"));
    let after = chrono::Utc::now();
    assert_eq!(logger.buffered_len(), LIMIT + 1);
    let events = buffered_events(&logger);
    assert_eq!(events[LIMIT - 1].action, "crossing");
    let warn = &events[LIMIT];
    assert_eq!(warn.action, CAPACITY_WARN_NOTE);
    assert_eq!(warn.level, LogLevel::Warn);
    logging::assert_uuid_v7(&warn.id);
    assert!(warn.context.is_empty());
    assert!(warn.extra.is_empty());
    assert!(warn.ts >= before && warn.ts <= after);
    logger.record(LogEvent::info("next"));
    assert_eq!(warn_count(&logger), 1);
}

#[test]
fn push_drops_the_oldest_event_to_store_the_capacity_warning() {
    let logger = test_logger();
    fill(&logger, CAPACITY);
    assert_eq!(logger.buffered_len(), CAPACITY);
    assert_eq!(warn_count(&logger), 1);
}
