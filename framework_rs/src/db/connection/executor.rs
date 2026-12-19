use sqlx::PgConnection;
use sqlx::PgExecutor;
use sqlx::PgPool;

use crate::db::connection::pool::Db;
use crate::db::connection::tx::Tx;

pub trait Executor<'e> {
    type Inner: PgExecutor<'e>;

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
