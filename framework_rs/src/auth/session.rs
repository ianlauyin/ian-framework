use std::fmt;

use axum::extract::{FromRequestParts, OptionalFromRequestParts};
use axum::http::request::Parts;

use crate::exception;
use crate::exception::Exception;
use crate::http::error_code;

pub mod config;
pub mod cookie;
pub mod store;
pub mod token;

pub use config::{SESSION_CONFIG_INVALID, SessionConfig};
pub use cookie::SessionCookie;
pub use store::{SESSION_STORE_COMMAND_FAILED, SessionStore};
pub use token::RANDOM_SOURCE_FAILED;

#[derive(Clone, PartialEq, Eq)]
pub struct Session<T = String> {
    pub token: String,
    pub subject: T,
}

impl<T: fmt::Debug> fmt::Debug for Session<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Session")
            .field("subject", &self.subject)
            .finish_non_exhaustive()
    }
}

impl<S: Send + Sync, T: Clone + Send + Sync + 'static> FromRequestParts<S> for Session<T> {
    type Rejection = Exception;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Exception> {
        let session =
            <Self as OptionalFromRequestParts<S>>::from_request_parts(parts, state).await?;
        session.ok_or_else(|| exception!(code = error_code::UNAUTHORIZED, "unauthorized"))
    }
}

impl<S: Send + Sync, T: Clone + Send + Sync + 'static> OptionalFromRequestParts<S> for Session<T> {
    type Rejection = Exception;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Option<Self>, Exception> {
        Ok(parts.extensions.get::<Self>().cloned())
    }
}
