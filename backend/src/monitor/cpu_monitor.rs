use std::fs;
use std::time::Duration;

use tokio::task::JoinHandle;
use tokio::time::MissedTickBehavior;
use tokio::time::interval;

use crate::app_error;
use crate::app_error::AppError;
use crate::logging::LogEvent;
use crate::logging::record_event;
use crate::monitor::alert::ThresholdAlert;
use crate::shutdown::ShutdownSignal;

const STAT_PATH: &str = "/proc/stat";
const ACTION: &str = "CPU/meetsThreshold";

pub const CPU_STAT_INVALID: &str = "CPU_STAT_INVALID";
pub const CPU_USAGE_INVALID: &str = "CPU_USAGE_INVALID";

#[derive(Debug, Clone)]
pub struct CpuMonitor {
    threshold_percent: f64,
    interval: Duration,
}

impl CpuMonitor {
    pub fn new(threshold_percent: f64, interval: Duration) -> Option<Self> {
        if !(threshold_percent > 0.0 && threshold_percent <= 100.0) || interval.is_zero() {
            record_event(
                LogEvent::warn_with_message(
                    "CPU/invalidConfig",
                    "the threshold must be more than 0 and at most 100, and the interval must not be zero",
                )
                .with_context("threshold_percent", threshold_percent)
                .with_context("interval_seconds", interval.as_secs_f64()),
            );
            return None;
        }
        Some(Self {
            threshold_percent,
            interval,
        })
    }

    pub fn spawn<F>(self, shutdown: ShutdownSignal, sink: F) -> JoinHandle<()>
    where
        F: Fn(LogEvent) + Send + 'static,
    {
        tokio::spawn(self.run(shutdown, sink, move || {
            parse_proc_stat_sample(&fs::read_to_string(STAT_PATH).ok()?).ok()
        }))
    }

    pub async fn run<F, S>(self, shutdown: ShutdownSignal, sink: F, mut sample: S)
    where
        F: Fn(LogEvent),
        S: FnMut() -> Option<CpuSample>,
    {
        let Some(mut previous) = sample() else {
            record_event(cannot_read_stat());
            return;
        };
        let mut ticker = interval(self.interval);
        ticker.set_missed_tick_behavior(MissedTickBehavior::Skip);
        ticker.tick().await;
        let stop = shutdown.wait_for_shutdown();
        tokio::pin!(stop);
        let mut alert = ThresholdAlert::new(ACTION, self.threshold_percent);
        let mut read_failed = false;
        loop {
            tokio::select! {
                biased;
                () = &mut stop => break,
                _ = ticker.tick() => {}
            }
            let Some(current) = sample() else {
                if !read_failed {
                    read_failed = true;
                    record_event(cannot_read_stat());
                }
                continue;
            };
            read_failed = false;
            if let Ok(percent) = cpu_usage_percent(previous, current)
                && let Some(event) = alert.check_threshold(percent)
            {
                sink(event);
            }
            previous = current;
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CpuSample {
    pub idle: u64,
    pub total: u64,
}

pub fn parse_proc_stat_sample(stat: &str) -> Result<CpuSample, AppError> {
    let Some(line) = stat.lines().next() else {
        return Err(app_error!(code = CPU_STAT_INVALID, "cpu stat is not valid"));
    };
    let mut fields = line.split_whitespace();
    if fields.next() != Some("cpu") {
        return Err(app_error!(code = CPU_STAT_INVALID, "cpu stat is not valid"));
    }
    let Some(values) = fields
        .take(8)
        .map(|field| field.parse::<u64>().ok())
        .collect::<Option<Vec<_>>>()
    else {
        return Err(app_error!(code = CPU_STAT_INVALID, "cpu stat is not valid"));
    };
    let (Some(idle_field), Some(wait_field)) = (values.get(3), values.get(4)) else {
        return Err(app_error!(code = CPU_STAT_INVALID, "cpu stat is not valid"));
    };
    let Some(idle) = idle_field.checked_add(*wait_field) else {
        return Err(app_error!(code = CPU_STAT_INVALID, "cpu stat is not valid"));
    };
    let Some(total) = values
        .iter()
        .try_fold(0_u64, |sum, value| sum.checked_add(*value))
    else {
        return Err(app_error!(code = CPU_STAT_INVALID, "cpu stat is not valid"));
    };
    Ok(CpuSample { idle, total })
}

pub fn cpu_usage_percent(previous: CpuSample, current: CpuSample) -> Result<f64, AppError> {
    let Some(total) = current.total.checked_sub(previous.total) else {
        return Err(app_error!(
            code = CPU_USAGE_INVALID,
            "cpu usage is not valid"
        ));
    };
    let Some(idle) = current.idle.checked_sub(previous.idle) else {
        return Err(app_error!(
            code = CPU_USAGE_INVALID,
            "cpu usage is not valid"
        ));
    };
    if total == 0 || idle > total {
        return Err(app_error!(
            code = CPU_USAGE_INVALID,
            "cpu usage is not valid"
        ));
    }
    Ok(100.0 * (total - idle) as f64 / total as f64)
}

fn cannot_read_stat() -> LogEvent {
    LogEvent::error("CPU/cannotReadStat", "cannot read the cpu stat file")
        .with_context("path", STAT_PATH)
}

#[cfg(test)]
mod test {
    use super::*;
    use std::sync::Arc;
    use std::sync::Mutex;
    use tokio::time::sleep;
    use tokio::time::timeout;

    const INTERVAL: Duration = Duration::from_secs(30);

    const fn sample(idle: u64, total: u64) -> CpuSample {
        CpuSample { idle, total }
    }

    fn sampler(samples: Vec<Option<CpuSample>>) -> impl FnMut() -> Option<CpuSample> {
        let mut samples = samples.into_iter();
        move || samples.next().flatten()
    }

    #[test]
    fn new_rejects_a_bad_threshold_or_interval() {
        for threshold in [0.0, -1.0, 100.1, f64::NAN] {
            assert!(CpuMonitor::new(threshold, INTERVAL).is_none());
        }
        for threshold in [0.1, 80.0, 100.0] {
            assert!(CpuMonitor::new(threshold, INTERVAL).is_some());
        }
        assert!(CpuMonitor::new(80.0, Duration::ZERO).is_none());
    }

    #[tokio::test]
    async fn spawn_stops_on_shutdown() {
        let shutdown = ShutdownSignal::new();
        let handle = CpuMonitor::new(100.0, Duration::from_millis(10))
            .unwrap()
            .spawn(shutdown.clone(), |_| {});
        shutdown.request_shutdown();
        timeout(Duration::from_secs(2), handle)
            .await
            .unwrap()
            .unwrap();
    }

    #[tokio::test]
    async fn run_sends_one_event_for_a_busy_cpu_and_skips_a_failed_read() {
        let shutdown = ShutdownSignal::new();
        let monitor = CpuMonitor::new(50.0, Duration::from_millis(5)).unwrap();
        let events = Arc::new(Mutex::new(Vec::new()));
        let sink_events = Arc::clone(&events);
        let samples = vec![
            Some(sample(0, 0)),
            None,
            Some(sample(0, 100)),
            Some(sample(0, 200)),
        ];
        let run = monitor.run(
            shutdown.clone(),
            move |event| sink_events.lock().unwrap().push(event),
            sampler(samples),
        );
        let task = tokio::spawn(run);
        sleep(Duration::from_millis(100)).await;
        shutdown.request_shutdown();
        timeout(Duration::from_secs(2), task)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(events.lock().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn run_stops_when_the_first_read_fails() {
        let shutdown = ShutdownSignal::new();
        let monitor = CpuMonitor::new(50.0, INTERVAL).unwrap();
        let run = monitor.run(shutdown, |_| {}, sampler(vec![None]));
        timeout(Duration::from_secs(2), run).await.unwrap();
    }

    #[test]
    fn parse_sample_counts_guest_time_inside_user_and_nice() {
        let stat = "cpu  100 10 50 800 40 5 5 0 7 3\n";
        assert_eq!(parse_proc_stat_sample(stat).unwrap(), sample(840, 1010));
    }

    #[test]
    fn parse_sample_reads_the_total_cpu_line() {
        let stat = "cpu  100 10 50 800 40 5 5 0 0 0\ncpu0 50 5 25 400 20 2 3 0 0 0\nintr 1\n";
        assert_eq!(parse_proc_stat_sample(stat).unwrap(), sample(840, 1010));
    }

    #[test]
    fn parse_sample_rejects_bad_text() {
        for stat in ["", "intr 1 2 3", "cpu  1 2 3", "cpu  a b c d e f g h"] {
            assert!(parse_proc_stat_sample(stat).is_err(), "{stat:?}");
        }
    }

    #[test]
    fn parse_sample_rejects_a_total_that_overflows() {
        let stat = format!("cpu  {} 1 0 0 0 0 0 0", u64::MAX);
        parse_proc_stat_sample(&stat).unwrap_err();
    }

    #[test]
    fn usage_percent_uses_the_change_between_samples() {
        assert_eq!(
            cpu_usage_percent(sample(0, 0), sample(25, 100)).unwrap(),
            75.0
        );
        assert_eq!(
            cpu_usage_percent(sample(10, 100), sample(110, 200)).unwrap(),
            0.0
        );
        cpu_usage_percent(sample(10, 100), sample(10, 100)).unwrap_err();
        cpu_usage_percent(sample(10, 100), sample(5, 50)).unwrap_err();
        cpu_usage_percent(sample(0, 0), sample(50, 40)).unwrap_err();
    }
}
