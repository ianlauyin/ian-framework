use sqlx::PgConnection;
use sqlx::Postgres;
use sqlx::Transaction;

use super::error::DB_QUERY_FAILED;
use super::error::to_exception;
use super::queries::log_db_query;
use crate::app_error;
use crate::app_error::AppError;

pub struct PostgresTransaction<'a> {
    inner: Transaction<'a, Postgres>,
    aborted: bool,
}

impl<'a> PostgresTransaction<'a> {
    pub(crate) const fn new(inner: Transaction<'a, Postgres>) -> Self {
        Self {
            inner,
            aborted: false,
        }
    }

    pub(crate) fn split(&mut self) -> (&mut PgConnection, &mut bool) {
        (&mut self.inner, &mut self.aborted)
    }

    pub async fn commit(self) -> Result<(), AppError> {
        log_db_query("DB/commit", None, async move {
            if self.aborted {
                let _ = self.inner.rollback().await;
                return Err(app_error!(
                    code = DB_QUERY_FAILED,
                    "commit transaction failed: transaction was aborted",
                ));
            }
            self.inner
                .commit()
                .await
                .map_err(|err| to_exception("commit transaction failed", err))
        })
        .await
    }

    pub async fn rollback(self) -> Result<(), AppError> {
        log_db_query("DB/rollback", None, async move {
            self.inner
                .rollback()
                .await
                .map_err(|err| to_exception("rollback transaction failed", err))
        })
        .await
    }
}
