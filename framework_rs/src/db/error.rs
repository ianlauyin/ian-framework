use std::error::Error;
use std::fmt;

use crate::exception;
use crate::exception::Exception;

pub const DB_URL_INVALID: &str = "DB_URL_INVALID";
pub const DB_CONNECT_FAILED: &str = "DB_CONNECT_FAILED";
pub const DB_MIGRATION_FAILED: &str = "DB_MIGRATION_FAILED";
pub const DB_QUERY_FAILED: &str = "DB_QUERY_FAILED";
pub const DB_NOT_FOUND: &str = "DB_NOT_FOUND";
pub const DB_UNIQUE_VIOLATION: &str = "DB_UNIQUE_VIOLATION";
pub const DB_FOREIGN_KEY_VIOLATION: &str = "DB_FOREIGN_KEY_VIOLATION";
pub const DB_NOT_NULL_VIOLATION: &str = "DB_NOT_NULL_VIOLATION";
pub const DB_CHECK_VIOLATION: &str = "DB_CHECK_VIOLATION";
pub const DB_INVALID_QUERY: &str = "DB_INVALID_QUERY";

pub struct DbError(Exception);

impl DbError {
    pub const fn new(inner: Exception) -> Self {
        Self(inner)
    }

    pub const fn code(&self) -> &'static str {
        self.0.code()
    }

    pub fn message(&self) -> &str {
        self.0.message()
    }

    pub fn into_exception(self) -> Exception {
        self.0
    }
}

impl fmt::Display for DbError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

impl fmt::Debug for DbError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.0, f)
    }
}

impl Error for DbError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.0.source()
    }
}

pub(crate) fn map_query_error(err: sqlx::Error) -> DbError {
    DbError(match &err {
        sqlx::Error::RowNotFound => {
            exception!(
                code = DB_NOT_FOUND,
                "database row was not found",
                source = err
            )
        }
        sqlx::Error::Database(db_err) => match db_err.code().as_deref() {
            Some("23505") => exception!(
                code = DB_UNIQUE_VIOLATION,
                "database unique constraint violation",
                source = err
            ),
            Some("23503") => exception!(
                code = DB_FOREIGN_KEY_VIOLATION,
                "database foreign key constraint violation",
                source = err
            ),
            Some("23502") => exception!(
                code = DB_NOT_NULL_VIOLATION,
                "database not-null constraint violation",
                source = err
            ),
            Some("23514") => exception!(
                code = DB_CHECK_VIOLATION,
                "database check constraint violation",
                source = err
            ),
            _ => exception!(
                code = DB_QUERY_FAILED,
                "database query failed",
                source = err
            ),
        },
        _ => exception!(
            code = DB_QUERY_FAILED,
            "database query failed",
            source = err
        ),
    })
}

pub(crate) fn map_connect_error(err: sqlx::Error) -> DbError {
    DbError(exception!(
        code = DB_CONNECT_FAILED,
        "cannot connect to postgresql",
        source = err
    ))
}

pub(crate) fn map_migration_error(err: impl Error + Send + Sync + 'static) -> DbError {
    DbError(exception!(
        code = DB_MIGRATION_FAILED,
        "database migration failed",
        source = err
    ))
}

pub(crate) fn invalid_query(message: &'static str) -> DbError {
    DbError(exception!(code = DB_INVALID_QUERY, message))
}
