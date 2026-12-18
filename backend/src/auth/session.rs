use std::fmt;

use axum::extract::FromRequestParts;
use axum::extract::OptionalFromRequestParts;
use axum::http::request::Parts;

use crate::app_error;
use crate::app_error::AppError;
use crate::http::error_response;

pub mod config;
pub mod cookie;
pub mod store;
pub mod token;

pub use config::SESSION_CONFIG_INVALID;
pub use config::SessionConfig;
pub use cookie::SessionCookie;
pub use store::RedisSessionStore;
pub use store::SESSION_STORE_COMMAND_FAILED;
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
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, AppError> {
        let session =
            <Self as OptionalFromRequestParts<S>>::from_request_parts(parts, state).await?;
        session.ok_or_else(|| app_error!(code = error_response::UNAUTHORIZED, "unauthorized"))
    }
}

impl<S: Send + Sync, T: Clone + Send + Sync + 'static> OptionalFromRequestParts<S> for Session<T> {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Option<Self>, AppError> {
        Ok(parts.extensions.get::<Self>().cloned())
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use axum::http::Request;

    fn parts(change: impl FnOnce(&mut Parts)) -> Parts {
        let (mut parts, ()) = Request::new(()).into_parts();
        change(&mut parts);
        parts
    }

    fn session() -> Session {
        Session {
            token: "a".repeat(64),
            subject: "7".to_owned(),
        }
    }

    async fn required(parts: &mut Parts) -> Result<Session, &'static str> {
        <Session as FromRequestParts<()>>::from_request_parts(parts, &())
            .await
            .map_err(|err| err.code())
    }

    async fn optional(parts: &mut Parts) -> Result<Option<Session>, &'static str> {
        <Session as OptionalFromRequestParts<()>>::from_request_parts(parts, &())
            .await
            .map_err(|err| err.code())
    }

    #[tokio::test]
    async fn a_loaded_session_is_given_to_the_handler() {
        let mut loaded = parts(|parts| {
            parts.extensions.insert(session());
        });
        assert_eq!(required(&mut loaded).await, Ok(session()));
        assert_eq!(optional(&mut loaded).await, Ok(Some(session())));
    }

    #[tokio::test]
    async fn no_session_is_unauthorized_only_when_required() {
        let mut empty = parts(|_| {});
        assert_eq!(required(&mut empty).await, Err("UNAUTHORIZED"));
        assert_eq!(optional(&mut empty).await, Ok(None));
    }
}
