use std::sync::Arc;
use std::sync::atomic::AtomicU32;
use std::sync::atomic::Ordering;
use std::time::Duration;

use tokio::time::sleep;
use tokio::time::timeout;

use ian_framework_rs::exception;
use ian_framework_rs::exception::Exception;
use ian_framework_rs::job;
use ian_framework_rs::job::Job;
use ian_framework_rs::job::Schedule;
use ian_framework_rs::logging::LogEvent;
use ian_framework_rs::logging::LogLevel;
use ian_framework_rs::shutdown::ShutdownReceiver;

use crate::logging::assert_uuid_v7;
use crate::logging::buffered_events;
use crate::logging::global_logger;
use crate::logging::wait_for;

struct ThreeRuns {
    runs: Arc<AtomicU32>,
}

impl Job for ThreeRuns {
    const NAME: &'static str = "threeRuns";
    const SCHEDULE: Schedule = Schedule::Every(Duration::from_millis(5));

    async fn runs_at_start(&mut self) -> bool {
        true
    }

    async fn run(&mut self) -> Result<Option<LogEvent>, Exception> {
        match self.runs.fetch_add(1, Ordering::SeqCst) {
            0 => {
                sleep(Duration::from_millis(20)).await;
                let mut event = LogEvent::info("JOB/threeRunsUpdated").with_context("rows", 3_u64);
                event.latency_ms = 999_999;
                Ok(Some(event))
            }
            1 => Ok(None),
            _ => Err(exception!(code = "JOB_TEST", "the run failed")),
        }
    }
}

struct Waits {
    runs: Arc<AtomicU32>,
}

impl Job for Waits {
    const NAME: &'static str = "waits";
    const SCHEDULE: Schedule = Schedule::Every(Duration::from_hours(1));

    async fn run(&mut self) -> Result<Option<LogEvent>, Exception> {
        self.runs.fetch_add(1, Ordering::SeqCst);
        Ok(None)
    }
}

#[tokio::test]
async fn it_records_the_event_of_each_run_and_stops_at_shutdown() {
    let logger = global_logger();
    let runs = Arc::new(AtomicU32::new(0));
    let shutdown = ShutdownReceiver::new();
    let task = job::spawn(ThreeRuns { runs: Arc::clone(&runs) }, shutdown.clone());
    wait_for(|| runs.load(Ordering::SeqCst) >= 3).await;
    shutdown.trigger();
    timeout(Duration::from_secs(5), task).await.unwrap().unwrap();

    let events: Vec<_> = buffered_events(logger).into_iter().filter(|event| event.action.starts_with("JOB/threeRuns")).collect();
    let updated: Vec<_> = events.iter().filter(|event| event.action == "JOB/threeRunsUpdated").collect();
    assert_eq!(updated.len(), 1);
    assert_uuid_v7(&updated[0].id);
    assert!((20..999_999).contains(&updated[0].latency_ms));
    assert_eq!(updated[0].context["rows"], serde_json::json!(3));
    let failed: Vec<_> = events.iter().filter(|event| event.action == "JOB/threeRunsFailed").collect();
    assert!(!failed.is_empty());
    assert_eq!(failed[0].level, LogLevel::Error);
    assert!(failed[0].error_message.as_deref().unwrap().contains("the run failed"));
    assert_eq!(events.len(), updated.len() + failed.len());
}

#[tokio::test]
async fn it_waits_for_the_schedule_when_it_does_not_run_at_start() {
    let runs = Arc::new(AtomicU32::new(0));
    let shutdown = ShutdownReceiver::new();
    let task = job::spawn(Waits { runs: Arc::clone(&runs) }, shutdown.clone());
    sleep(Duration::from_millis(50)).await;
    shutdown.trigger();
    timeout(Duration::from_secs(5), task).await.unwrap().unwrap();
    assert_eq!(runs.load(Ordering::SeqCst), 0);
}
