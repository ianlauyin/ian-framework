use std::collections::VecDeque;

use crate::logging::LogEvent;

pub const LOG_BUFFER_CAPACITY: usize = 20_000;
pub const MAX_LOG_EVENTS_PER_BATCH: usize = 1_000;
pub const BUFFER_HIGH_WATERMARK_ACTION: &str = "SHIPPER/capacityMeets80%";

pub(crate) struct LogBuffer {
    pub(crate) events: VecDeque<LogEvent>,
    capacity_warned: bool,
}

impl LogBuffer {
    pub(crate) const fn new() -> Self {
        Self {
            events: VecDeque::new(),
            capacity_warned: false,
        }
    }

    pub(crate) fn len(&self) -> usize {
        self.events.len()
    }

    pub(crate) fn push(&mut self, event: LogEvent) {
        while self.events.len() >= LOG_BUFFER_CAPACITY {
            self.events.pop_front();
        }
        self.events.push_back(event);
        if !self.capacity_warned && self.meets_capacity_warn() {
            while self.events.len() >= LOG_BUFFER_CAPACITY {
                self.events.pop_front();
            }
            self.events
                .push_back(LogEvent::warn(BUFFER_HIGH_WATERMARK_ACTION));
            self.capacity_warned = true;
        }
    }

    pub(crate) fn take_chunk(&mut self, max: usize) -> Vec<LogEvent> {
        let count = max.min(self.events.len());
        self.events.drain(..count).collect()
    }

    pub(crate) fn restore(&mut self, batch: Vec<LogEvent>) {
        for event in batch.into_iter().rev() {
            self.events.push_front(event);
        }
        while self.events.len() > LOG_BUFFER_CAPACITY {
            self.events.pop_front();
        }
    }

    pub(crate) fn shipped(&mut self) {
        if !self.meets_capacity_warn() {
            self.capacity_warned = false;
        }
    }

    fn meets_capacity_warn(&self) -> bool {
        (self.events.len() as u128) * 5 >= (LOG_BUFFER_CAPACITY as u128) * 4
    }
}

impl Default for LogBuffer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::logging::LogLevel;
    use crate::logging::ServerLogger;
    use crate::logging::test::assert_uuid_v7;
    use crate::logging::test::default_shipper;

    const LIMIT: usize = LOG_BUFFER_CAPACITY / 5 * 4;

    fn test_logger() -> ServerLogger {
        ServerLogger::new(default_shipper("log-buffer"), Vec::new()).unwrap()
    }

    fn fill(logger: &ServerLogger, count: usize) {
        for index in 0..count {
            logger.record(LogEvent::info(index.to_string()));
        }
    }

    fn warn_count(logger: &ServerLogger) -> usize {
        logger
            .buffered_events()
            .iter()
            .filter(|event| event.action == BUFFER_HIGH_WATERMARK_ACTION)
            .count()
    }

    #[test]
    fn push_drops_the_oldest_event_when_full() {
        let logger = test_logger();
        fill(&logger, LOG_BUFFER_CAPACITY + 5);
        assert_eq!(logger.buffered_len(), LOG_BUFFER_CAPACITY);
        assert_ne!(logger.buffered_events()[0].action, "0");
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
        let events = logger.buffered_events();
        assert_eq!(events[LIMIT - 1].action, "crossing");
        let warn = &events[LIMIT];
        assert_eq!(warn.action, BUFFER_HIGH_WATERMARK_ACTION);
        assert_eq!(warn.level, LogLevel::Warn);
        assert_uuid_v7(&warn.id);
        assert!(warn.context.is_empty());
        assert!(warn.extra.is_empty());
        assert!(warn.timestamp >= before && warn.timestamp <= after);
        logger.record(LogEvent::info("next"));
        assert_eq!(warn_count(&logger), 1);
    }

    #[test]
    fn push_drops_the_oldest_event_to_store_the_capacity_warning() {
        let logger = test_logger();
        fill(&logger, LOG_BUFFER_CAPACITY);
        assert_eq!(logger.buffered_len(), LOG_BUFFER_CAPACITY);
        assert_eq!(warn_count(&logger), 1);
    }
}
