use std::time::Instant;

use crate::logging::LogEvent;
use crate::logging::record_event;

pub async fn log_operation<T>(
    work: impl Future<Output = T>,
    to_event: impl FnOnce(&mut T) -> LogEvent,
) -> T {
    let started = Instant::now();
    let mut output = work.await;
    record_event(to_event(&mut output).with_latency(started.elapsed()));
    output
}
