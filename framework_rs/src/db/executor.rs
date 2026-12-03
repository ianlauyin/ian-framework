use sqlx::{Acquire, PgConnection, PgExecutor, PgPool, Postgres};

use super::pool::Db;
use super::tx::Tx;

pub trait Executor<'e> {
    type Inner: PgExecutor<'e> + Acquire<'e, Database = Postgres>;

    fn into_pg_executor(self) -> (Self::Inner, Option<&'e mut bool>);
}

impl<'e> Executor<'e> for &'e Db {
    type Inner = &'e PgPool;

    fn into_pg_executor(self) -> (Self::Inner, Option<&'e mut bool>) {
        (self.pool(), None)
    }
}

impl<'e> Executor<'e> for &'e PgPool {
    type Inner = &'e PgPool;

    fn into_pg_executor(self) -> (Self::Inner, Option<&'e mut bool>) {
        (self, None)
    }
}

impl<'e> Executor<'e> for &'e mut Tx<'_> {
    type Inner = &'e mut PgConnection;

    fn into_pg_executor(self) -> (Self::Inner, Option<&'e mut bool>) {
        let (conn, aborted) = self.split();
        (conn, Some(aborted))
    }
}

impl<'e> Executor<'e> for &'e mut PgConnection {
    type Inner = &'e mut PgConnection;

    fn into_pg_executor(self) -> (Self::Inner, Option<&'e mut bool>) {
        (self, None)
    }
}
