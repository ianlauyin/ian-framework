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

const PG_UNIQUE_VIOLATION: &str = "23505";
const PG_FOREIGN_KEY_VIOLATION: &str = "23503";
const PG_NOT_NULL_VIOLATION: &str = "23502";
const PG_CHECK_VIOLATION: &str = "23514";

pub(crate) fn to_exception(message: &'static str, err: sqlx::Error) -> Exception {
    exception!(code = error_code(&err), message, source = err)
}

#[allow(clippy::wildcard_enum_match_arm, reason = "`sqlx::Error` is non-exhaustive, and each other error is a failed query.")]
fn error_code(err: &sqlx::Error) -> &'static str {
    match err {
        sqlx::Error::RowNotFound => DB_NOT_FOUND,
        sqlx::Error::Database(db_err) => match db_err.code().as_deref() {
            Some(PG_UNIQUE_VIOLATION) => DB_UNIQUE_VIOLATION,
            Some(PG_FOREIGN_KEY_VIOLATION) => DB_FOREIGN_KEY_VIOLATION,
            Some(PG_NOT_NULL_VIOLATION) => DB_NOT_NULL_VIOLATION,
            Some(PG_CHECK_VIOLATION) => DB_CHECK_VIOLATION,
            _ => DB_QUERY_FAILED,
        },
        sqlx::Error::Encode(_)
        | sqlx::Error::Decode(_)
        | sqlx::Error::ColumnDecode { .. }
        | sqlx::Error::ColumnNotFound(_)
        | sqlx::Error::ColumnIndexOutOfBounds { .. }
        | sqlx::Error::TypeNotFound { .. } => DB_INVALID_QUERY,
        sqlx::Error::Io(_) | sqlx::Error::Tls(_) | sqlx::Error::PoolTimedOut | sqlx::Error::PoolClosed => DB_CONNECT_FAILED,
        _ => DB_QUERY_FAILED,
    }
}
