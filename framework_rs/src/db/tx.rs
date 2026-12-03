use sqlx::{Executor as _, PgConnection, Postgres, Transaction};

use super::error::{DbError, map_query_error};

pub struct Tx<'a> {
    inner: Transaction<'a, Postgres>,
}

impl<'a> Tx<'a> {
    pub(crate) const fn new(inner: Transaction<'a, Postgres>) -> Self {
        Self { inner }
    }

    pub fn conn(&mut self) -> &mut PgConnection {
        &mut self.inner
    }

    pub async fn commit(mut self) -> Result<(), DbError> {
        if let Err(err) = (&mut *self.inner).execute("SELECT 1").await {
            let _ = self.inner.rollback().await;
            return Err(map_query_error(err));
        }
        self.inner.commit().await.map_err(map_query_error)
    }

    pub async fn rollback(self) -> Result<(), DbError> {
        self.inner.rollback().await.map_err(map_query_error)
    }
}
