use sqlx::{Executor as _, PgConnection, Postgres, Transaction};

use super::error::map_query_error;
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
            return Err(map_query_error(err));
        }
        self.inner.commit().await.map_err(map_query_error)
    }

    pub async fn rollback(self) -> Result<(), Exception> {
        self.inner.rollback().await.map_err(map_query_error)
    }
}
