use serde::Deserialize;
use serde::Serialize;

use crate::logging::LogEvent;

#[derive(Debug, Serialize, Deserialize)]
pub struct LogBatchRequest {
    pub events: Vec<LogEvent>,
}
