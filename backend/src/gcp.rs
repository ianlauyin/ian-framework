pub mod error;
pub mod project;
pub mod secret_manager;

#[cfg(feature = "gcs")]
pub mod storage;

pub use error::API_FAILED;
pub use error::AUTH_FAILED;
pub use error::CLIENT_BUILD_FAILED;
pub use error::PRECONDITION_FAILED;
pub use error::RESOURCE_NOT_FOUND;
pub use error::SERVICE_UNAVAILABLE;
pub use error::TRANSPORT_FAILED;
pub use project::PROJECT_ID_INVALID;
pub use secret_manager::SECRET_ID_INVALID;
pub use secret_manager::SECRET_VALUE_EMPTY;
pub use secret_manager::SECRET_VALUE_NOT_UTF8;
pub use secret_manager::SecretManagerClient;
