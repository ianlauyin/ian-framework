use std::time::Duration;
use std::time::Instant;

use chrono::DateTime;
use chrono::Datelike as _;
use chrono::FixedOffset;
use chrono::Timelike as _;
use chrono::Weekday;
use tokio::task::JoinHandle;
use tokio::time::sleep;

use crate::exception::Exception;
use crate::logging::LogEvent;
use crate::logging::new_id;
use crate::logging::record;
use crate::logging::request_scope::RequestScope;
use crate::shutdown::ShutdownReceiver;
use crate::time::hkt_now;

const DAY_SECS: i64 = 24 * 60 * 60;
const HOUR_SECS: u32 = 60 * 60;
const WEEK_HOURS: u32 = 7 * 24;
const WEEK: Duration = Duration::from_hours(7 * 24);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Schedule {
    /// Each day at this hour, Hong Kong time.
    Daily { hour: u32 },
    /// Each full hour from `first_hour` to `last_hour`, Monday to Friday, Hong Kong time.
    Weekdays { first_hour: u32, last_hour: u32 },
    /// This time after the end of each run.
    Every(Duration),
}

impl Schedule {
    pub fn delay(self, now: DateTime<FixedOffset>) -> Duration {
        match self {
            Self::Daily { hour } => {
                let wait = (i64::from(hour) * 3600 - i64::from(now.num_seconds_from_midnight())).rem_euclid(DAY_SECS);
                Duration::from_secs(if wait == 0 { DAY_SECS } else { wait }.unsigned_abs())
            }
            Self::Weekdays { first_hour, last_hour } => {
                let to_next_hour = HOUR_SECS - now.num_seconds_from_midnight() % HOUR_SECS;
                let wait = (0..WEEK_HOURS).map(|hours| Duration::from_secs(u64::from(to_next_hour + hours * HOUR_SECS))).find(|&wait| {
                    let run = now + wait;
                    !matches!(run.weekday(), Weekday::Sat | Weekday::Sun) && (first_hour..=last_hour).contains(&run.hour())
                });
                wait.unwrap_or(WEEK)
            }
            Self::Every(interval) => interval,
        }
    }
}

pub trait Job: Send + 'static {
    /// The failure event is `JOB/{NAME}Failed`.
    const NAME: &'static str;
    const SCHEDULE: Schedule;

    fn runs_at_start(&mut self) -> impl Future<Output = bool> + Send {
        async { false }
    }

    /// `Ok(None)` is a run that did nothing, and it records no event.
    fn run(&mut self) -> impl Future<Output = Result<Option<LogEvent>, Exception>> + Send;
}

pub fn spawn<J: Job>(mut job: J, shutdown: ShutdownReceiver) -> JoinHandle<()> {
    tokio::spawn(async move {
        let mut delay = if job.runs_at_start().await { Duration::ZERO } else { J::SCHEDULE.delay(hkt_now()) };
        loop {
            tokio::select! {
                biased;
                () = shutdown.wait() => return,
                () = sleep(delay) => {}
            }
            run_once(&mut job).await;
            delay = J::SCHEDULE.delay(hkt_now());
        }
    })
}

async fn run_once<J: Job>(job: &mut J) {
    let id = new_id();
    let scope = RequestScope::new(&id);
    let started = Instant::now();
    let mut event = match scope.clone().run(job.run()).await {
        Ok(Some(event)) => event,
        Ok(None) => return,
        Err(err) => LogEvent::error_from(format!("JOB/{}Failed", J::NAME), &err),
    };
    event.id = id;
    scope.write_totals(&mut event.extra);
    record(event.with_latency(started.elapsed()));
}

#[cfg(test)]
mod test {
    use super::*;

    use chrono::TimeZone as _;

    fn hkt(hour: u32, minute: u32) -> DateTime<FixedOffset> {
        FixedOffset::east_opt(8 * 3600).unwrap().with_ymd_and_hms(2026, 11, 24, hour, minute, 0).unwrap()
    }

    fn daily(now: DateTime<FixedOffset>, hour: u32) -> Duration {
        Schedule::Daily { hour }.delay(now)
    }

    #[test]
    fn before_the_run_time_waits_to_today() {
        assert_eq!(daily(hkt(9, 30), 10), Duration::from_mins(30));
        assert_eq!(daily(hkt(9, 59) + Duration::from_secs(59), 10), Duration::from_secs(1));
    }

    #[test]
    fn at_the_run_time_waits_one_day() {
        assert_eq!(daily(hkt(10, 0), 10), Duration::from_hours(24));
    }

    #[test]
    fn after_the_run_time_waits_to_tomorrow() {
        assert_eq!(daily(hkt(23, 0), 10), Duration::from_hours(11));
    }

    #[test]
    fn run_hour_0_waits_to_the_next_midnight() {
        assert_eq!(daily(hkt(23, 30), 0), Duration::from_mins(30));
        assert_eq!(daily(hkt(0, 0), 0), Duration::from_hours(24));
    }

    // 2026-11-24 is a Tuesday.
    fn weekdays(now: DateTime<FixedOffset>) -> Duration {
        Schedule::Weekdays { first_hour: 8, last_hour: 19 }.delay(now)
    }

    #[test]
    fn weekdays_waits_to_the_next_full_hour_in_the_hours() {
        assert_eq!(weekdays(hkt(7, 30)), Duration::from_mins(30));
        assert_eq!(weekdays(hkt(8, 0)), Duration::from_hours(1));
        assert_eq!(weekdays(hkt(18, 59) + Duration::from_secs(59)), Duration::from_secs(1));
    }

    #[test]
    fn weekdays_after_the_last_hour_waits_to_the_first_hour_of_tomorrow() {
        assert_eq!(weekdays(hkt(19, 0)), Duration::from_hours(13));
        assert_eq!(weekdays(hkt(23, 30)), Duration::from_mins(8 * 60 + 30));
    }

    #[test]
    fn weekdays_skips_saturday_and_sunday() {
        let friday = hkt(19, 0) + Duration::from_hours(3 * 24);
        assert_eq!(weekdays(friday), Duration::from_hours(2 * 24 + 13));
        assert_eq!(weekdays(friday + Duration::from_hours(24)), Duration::from_hours(24 + 13));
    }

    #[test]
    fn weekdays_with_no_hour_waits_one_week() {
        assert_eq!(Schedule::Weekdays { first_hour: 9, last_hour: 8 }.delay(hkt(9, 30)), Duration::from_hours(7 * 24));
    }

    #[test]
    fn every_waits_the_interval() {
        assert_eq!(Schedule::Every(Duration::from_secs(90)).delay(hkt(9, 30)), Duration::from_secs(90));
    }
}
