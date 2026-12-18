#![cfg_attr(not(any(feature = "db", feature = "redis")), expect(dead_code))]

use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::PoisonError;
use std::time::Duration;

use crate::app_error::AppError;
use crate::logging::LogEvent;
use crate::logging::LogValue;
use crate::logging::record_event;

tokio::task_local! {
    static SCOPE: RequestOperationLog;
}

#[derive(Clone, Copy)]
pub(crate) enum OperationKind {
    #[cfg_attr(not(feature = "db"), expect(dead_code))]
    PostgresPool,
    #[cfg_attr(not(feature = "redis"), expect(dead_code))]
    RedisClient,
}

#[derive(Clone)]
pub(crate) struct RequestOperationLog {
    id: Arc<str>,
    totals: Arc<Mutex<[(u64, Duration); 2]>>,
}

impl RequestOperationLog {
    pub(crate) fn new(id: &str) -> Self {
        Self {
            id: id.into(),
            totals: Arc::default(),
        }
    }

    pub(crate) async fn run<F: Future>(self, work: F) -> F::Output {
        SCOPE.scope(self, work).await
    }

    pub(crate) fn write_totals(&self, extra: &mut BTreeMap<String, LogValue>) {
        let [db, redis] = *self.totals.lock().unwrap_or_else(PoisonError::into_inner);
        for (kind, (count, elapsed)) in [("db", db), ("redis", redis)] {
            if count > 0 {
                extra.insert(format!("{kind}_count"), count.into());
                extra.insert(format!("{kind}_ms"), elapsed_ms(elapsed).into());
            }
        }
    }

    fn add(&self, kind: OperationKind, elapsed: Duration) {
        let mut totals = self.totals.lock().unwrap_or_else(PoisonError::into_inner);
        let [db, redis] = &mut *totals;
        let total = match kind {
            OperationKind::PostgresPool => db,
            OperationKind::RedisClient => redis,
        };
        total.0 += 1;
        total.1 += elapsed;
    }
}

pub(crate) fn record_request_operation<T>(
    kind: OperationKind,
    action: &'static str,
    table: Option<&'static str>,
    result: &Result<T, AppError>,
    elapsed: Duration,
    slow: Duration,
) {
    let scope = SCOPE.try_with(Clone::clone).ok();
    if let Some(scope) = &scope {
        scope.add(kind, elapsed);
    }
    let event = match (result, &scope) {
        (Err(err), Some(_)) => LogEvent::error(action, err.code()),
        (Err(err), None) => LogEvent::error_from_error(action, err),
        (Ok(_), _) if elapsed >= slow => LogEvent::warn(action),
        (Ok(_), _) => LogEvent::info(action),
    };
    let event = match scope {
        Some(scope) => event.with_context("request_id", &*scope.id),
        None => event,
    };
    let event = match table {
        Some(table) => event.with_extra("table", table),
        None => event,
    };
    record_event(event.with_latency(elapsed));
}

fn elapsed_ms(elapsed: Duration) -> u64 {
    u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX)
}
