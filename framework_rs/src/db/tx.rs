use sqlx::{Executor as _, PgConnection, Postgres, Transaction};

use super::error::to_exception;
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
        if let Err(err) = (&mut *self.inner).execute("SELECT 1").await {
            let _ = self.inner.rollback().await;
            return Err(to_exception("check transaction failed", err));
        }
        self.inner
            .commit()
            .await
            .map_err(|err| to_exception("commit transaction failed", err))
    }

    pub async fn rollback(self) -> Result<(), Exception> {
        self.inner
            .rollback()
            .await
            .map_err(|err| to_exception("rollback transaction failed", err))
    }
}
