use crate::logging::LogEvent;
use crate::logging::ServerLogger;
use crate::logging::logger::trace_event::write_tracing_event;

pub fn record_event(event: LogEvent) {
    match ServerLogger::global() {
        Some(logger) => logger.record(event),
        None => write_tracing_event(&event),
    }
}
