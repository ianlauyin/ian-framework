use std::pin::Pin;

use crate::app_error::AppError;
use crate::logging::LogEvent;

mod http_log_shipper;

pub use http_log_shipper::API_KEY_HEADER_INVALID;
pub use http_log_shipper::HTTP_CLIENT_BUILD_FAILED;
pub use http_log_shipper::HttpLogBatchSender;
pub use http_log_shipper::LOG_ENCODE_FAILED;
pub use http_log_shipper::LOG_SHIP_FAILED;

pub trait LogBatchSender: Send + Sync {
    fn ship<'a>(
        &'a self,
        events: &'a [LogEvent],
    ) -> Pin<Box<dyn Future<Output = Result<(), AppError>> + Send + 'a>>;
}
