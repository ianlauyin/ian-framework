use sqlx::PgConnection;
use sqlx::PgExecutor;
use sqlx::PgPool;

use super::pool::PostgresPool;
use super::transaction::PostgresTransaction;

pub trait PostgresExecutor<'e> {
    type Inner: PgExecutor<'e>;

    fn into_pg_executor(self) -> (Self::Inner, Option<&'e mut bool>);
}

impl<'e> PostgresExecutor<'e> for &'e PostgresPool {
    type Inner = &'e PgPool;

    fn into_pg_executor(self) -> (Self::Inner, Option<&'e mut bool>) {
        (self.pool(), None)
    }
}

impl<'e> PostgresExecutor<'e> for &'e PgPool {
    type Inner = &'e PgPool;

    fn into_pg_executor(self) -> (Self::Inner, Option<&'e mut bool>) {
        (self, None)
    }
}

impl<'e> PostgresExecutor<'e> for &'e mut PostgresTransaction<'_> {
    type Inner = &'e mut PgConnection;

    fn into_pg_executor(self) -> (Self::Inner, Option<&'e mut bool>) {
        let (conn, aborted) = self.split();
        (conn, Some(aborted))
    }
}

impl<'e> PostgresExecutor<'e> for &'e mut PgConnection {
    type Inner = &'e mut PgConnection;

    fn into_pg_executor(self) -> (Self::Inner, Option<&'e mut bool>) {
        (self, None)
    }
}
