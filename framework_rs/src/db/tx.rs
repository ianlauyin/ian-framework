use sqlx::{Executor as _, PgConnection, Postgres, Transaction};

use super::error::to_exception;
use super::ops::with_db_log;
use crate::exception::Exception;

pub struct Tx<'a> {
    inner: Transaction<'a, Postgres>,
}

impl<'a> Tx<'a> {
    pub(crate) const fn new(inner: Transaction<'a, Postgres>) -> Self {
        Self { inner }
    }

    pub(crate) fn conn(&mut self) -> &mut PgConnection {
        &mut self.inner
    }

    pub async fn commit(mut self) -> Result<(), Exception> {
        with_db_log("DB/commit", None, async move {
            if let Err(err) = (&mut *self.inner).execute("SELECT 1").await {
                let _ = self.inner.rollback().await;
                return Err(to_exception("check transaction failed", err));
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
