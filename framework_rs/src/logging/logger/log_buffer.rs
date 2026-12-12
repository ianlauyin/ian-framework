use std::collections::VecDeque;

use crate::logging::LogEvent;

pub const CAPACITY: usize = 20_000;
pub const SHIP_CHUNK: usize = 1_000;
pub const CAPACITY_WARN_NOTE: &str = "SHIPPER/capacityMeets80%";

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
        while self.events.len() >= CAPACITY {
            self.events.pop_front();
        }
        self.events.push_back(event);
        if !self.capacity_warned && self.meets_capacity_warn() {
            while self.events.len() >= CAPACITY {
                self.events.pop_front();
            }
            self.events.push_back(LogEvent::warn(CAPACITY_WARN_NOTE));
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
        while self.events.len() > CAPACITY {
            self.events.pop_front();
        }
    }

    pub(crate) fn shipped(&mut self) {
        if !self.meets_capacity_warn() {
            self.capacity_warned = false;
        }
    }

    fn meets_capacity_warn(&self) -> bool {
        (self.events.len() as u128) * 5 >= (CAPACITY as u128) * 4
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
    use crate::logging::Logger;
    use crate::logging::test::assert_uuid_v7;
    use crate::logging::test::default_shipper;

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
        logger
            .buffered_events()
            .iter()
            .filter(|event| event.action == CAPACITY_WARN_NOTE)
            .count()
    }

    #[test]
    fn push_drops_the_oldest_event_when_full() {
        let logger = test_logger();
        fill(&logger, CAPACITY + 5);
        assert_eq!(logger.buffered_len(), CAPACITY);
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
        assert_eq!(warn.action, CAPACITY_WARN_NOTE);
        assert_eq!(warn.level, LogLevel::Warn);
        assert_uuid_v7(&warn.id);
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
}
