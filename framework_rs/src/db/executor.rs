use sqlx::{Acquire, PgConnection, PgExecutor, PgPool, Postgres};

use super::pool::Db;
use super::tx::Tx;

pub trait Executor<'e> {
    type Inner: PgExecutor<'e> + Acquire<'e, Database = Postgres>;

    fn into_pg_executor(self) -> Self::Inner;
}

impl<'e> Executor<'e> for &'e Db {
    type Inner = &'e PgPool;

    fn into_pg_executor(self) -> Self::Inner {
        self.pool()
    }
}

impl<'e> Executor<'e> for &'e PgPool {
    type Inner = &'e PgPool;

    fn into_pg_executor(self) -> Self::Inner {
        self
    }
}

impl<'e> Executor<'e> for &'e mut Tx<'_> {
    type Inner = &'e mut PgConnection;

    fn into_pg_executor(self) -> Self::Inner {
        self.conn()
    }
}

impl<'e> Executor<'e> for &'e mut PgConnection {
    type Inner = &'e mut PgConnection;

    fn into_pg_executor(self) -> Self::Inner {
        self
    }
}
