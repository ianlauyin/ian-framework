use std::time::{Duration, Instant};

use crate::exception::Exception;
use crate::logging::LogEvent;
use crate::logging::record;

pub async fn with_log<T>(
    work: impl Future<Output = T>,
    to_event: impl FnOnce(&mut T) -> LogEvent,
) -> T {
    let started = Instant::now();
    let mut output = work.await;
    record(to_event(&mut output).with_latency(started.elapsed()));
    output
}

pub fn op_event<T>(
    action: &'static str,
    result: &Result<T, Exception>,
    elapsed: Duration,
    slow: Duration,
) -> LogEvent {
    let event = match result {
        Err(err) => LogEvent::error_from(action, err),
        Ok(_) if elapsed >= slow => LogEvent::warn(action),
        Ok(_) => LogEvent::info(action),
    };
    event.with_latency(elapsed)
}
