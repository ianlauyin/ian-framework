use crate::logging::LogEvent;
use crate::logging::Logger;
use crate::logging::logger::trace_event::trace_event;

pub fn record(event: LogEvent) {
    match Logger::get() {
        Some(logger) => logger.record(event),
        None => trace_event(&event),
    }
}
