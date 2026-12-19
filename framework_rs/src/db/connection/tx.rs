use sqlx::PgConnection;
use sqlx::Postgres;
use sqlx::Transaction;

use crate::db::error::DB_QUERY_FAILED;
use crate::db::error::to_exception;
use crate::db::ops::with_db_log;
use crate::exception;
use crate::exception::Exception;

pub struct Tx<'a> {
    inner: Transaction<'a, Postgres>,
    aborted: bool,
}

impl<'a> Tx<'a> {
    pub(crate) const fn new(inner: Transaction<'a, Postgres>) -> Self {
        Self {
            inner,
            aborted: false,
        }
    }

    pub(crate) fn split(&mut self) -> (&mut PgConnection, &mut bool) {
        (&mut self.inner, &mut self.aborted)
    }

    pub async fn commit(self) -> Result<(), Exception> {
        with_db_log("DB/commit", None, async move {
            if self.aborted {
                let _ = self.inner.rollback().await;
                return Err(exception!(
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

    pub async fn rollback(self) -> Result<(), Exception> {
        with_db_log("DB/rollback", None, async move {
            self.inner
                .rollback()
                .await
                .map_err(|err| to_exception("rollback transaction failed", err))
        })
        .await
    }
}
