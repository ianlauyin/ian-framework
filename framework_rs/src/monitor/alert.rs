use crate::logging::LogEvent;

pub struct Alert {
    action: &'static str,
    threshold_percent: f64,
    active: bool,
}

impl Alert {
    pub const fn new(action: &'static str, threshold_percent: f64) -> Self {
        Self {
            action,
            threshold_percent,
            active: false,
        }
    }

    pub fn check(&mut self, percent: f64) -> Option<LogEvent> {
        if percent < self.threshold_percent {
            self.active = false;
            return None;
        }
        if self.active {
            return None;
        }
        self.active = true;
        Some(
            LogEvent::warn(self.action)
                .with_extra("percent", round_one(percent))
                .with_extra("threshold_percent", self.threshold_percent),
        )
    }
}

fn round_one(value: f64) -> f64 {
    (value * 10.0).round() / 10.0
}

#[cfg(test)]
mod test {
    use super::*;

    use crate::logging::LogLevel;

    use serde_json::json;

    #[test]
    fn alert_gives_one_event_for_each_rise() {
        let mut alert = Alert::new("CPU/meetsThreshold", 80.0);
        assert!(alert.check(79.9).is_none());
        let event = alert.check(85.26).unwrap();
        assert_eq!(event.action, "CPU/meetsThreshold");
        assert_eq!(event.level, LogLevel::Warn);
        assert_eq!(event.extra["percent"], json!(85.3));
        assert_eq!(event.extra["threshold_percent"], json!(80.0));
        assert!(alert.check(95.0).is_none());
        assert!(alert.check(80.0).is_none());
        assert!(alert.check(10.0).is_none());
        assert!(alert.check(80.0).is_some());
    }
}
