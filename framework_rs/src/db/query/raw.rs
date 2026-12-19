use sqlx::Arguments as _;
use sqlx::AssertSqlSafe;
use sqlx::Decode;
use sqlx::Encode;
use sqlx::FromRow;
use sqlx::Postgres;
use sqlx::Type;
use sqlx::error::BoxDynError;
use sqlx::postgres::PgArguments;
use sqlx::postgres::PgRow;

use crate::db::connection::executor::Executor;
use crate::db::error::to_exception;
use crate::db::ops::with_db_op;
use crate::exception::Exception;

pub struct RawQuery<'a> {
    sql: &'a str,
    args: PgArguments,
    encode_error: Option<BoxDynError>,
}

impl<'a> RawQuery<'a> {
    pub(crate) fn new(sql: &'a str) -> Self {
        Self {
            sql,
            args: PgArguments::default(),
            encode_error: None,
        }
    }

    pub fn bind<T>(mut self, value: T) -> Self
    where
        T: Encode<'a, Postgres> + Type<Postgres> + Send + 'a,
    {
        if self.encode_error.is_none()
            && let Err(err) = self.args.add(value)
        {
            self.encode_error = Some(err);
        }
        self
    }

    pub fn execute<'e, E>(self, exec: E) -> impl Future<Output = Result<u64, Exception>> + Send + 'e
    where
        'a: 'e,
        E: Executor<'e> + 'e,
    {
        let (pg_exec, aborted) = exec.into_pg_executor();
        with_db_op("DB/sql", None, aborted, async move {
            if let Some(err) = self.encode_error {
                return Err(to_exception(
                    "encode sql argument failed",
                    sqlx::Error::Encode(err),
                ));
            }
            let result = sqlx::query_with(AssertSqlSafe(self.sql), self.args)
                .execute(pg_exec)
                .await
                .map_err(|err| to_exception("run sql failed", err))?;
            Ok(result.rows_affected())
        })
    }

    pub fn fetch_all<'e, E, T>(
        self,
        exec: E,
    ) -> impl Future<Output = Result<Vec<T>, Exception>> + Send + 'e
    where
        'a: 'e,
        E: Executor<'e> + 'e,
        T: for<'r> FromRow<'r, PgRow> + Send + Unpin + 'e,
    {
        let (pg_exec, aborted) = exec.into_pg_executor();
        with_db_op("DB/sql", None, aborted, async move {
            if let Some(err) = self.encode_error {
                return Err(to_exception(
                    "encode sql argument failed",
                    sqlx::Error::Encode(err),
                ));
            }
            sqlx::query_as_with::<Postgres, T, _>(AssertSqlSafe(self.sql), self.args)
                .fetch_all(pg_exec)
                .await
                .map_err(|err| to_exception("run sql failed", err))
        })
    }

    pub fn fetch_one<'e, E, T>(
        self,
        exec: E,
    ) -> impl Future<Output = Result<T, Exception>> + Send + 'e
    where
        'a: 'e,
        E: Executor<'e> + 'e,
        T: for<'r> FromRow<'r, PgRow> + Send + Unpin + 'e,
    {
        let (pg_exec, aborted) = exec.into_pg_executor();
        with_db_op("DB/sql", None, aborted, async move {
            if let Some(err) = self.encode_error {
                return Err(to_exception(
                    "encode sql argument failed",
                    sqlx::Error::Encode(err),
                ));
            }
            sqlx::query_as_with::<Postgres, T, _>(AssertSqlSafe(self.sql), self.args)
                .fetch_one(pg_exec)
                .await
                .map_err(|err| to_exception("run sql failed", err))
        })
    }

    pub fn fetch_optional<'e, E, T>(
        self,
        exec: E,
    ) -> impl Future<Output = Result<Option<T>, Exception>> + Send + 'e
    where
        'a: 'e,
        E: Executor<'e> + 'e,
        T: for<'r> FromRow<'r, PgRow> + Send + Unpin + 'e,
    {
        let (pg_exec, aborted) = exec.into_pg_executor();
        with_db_op("DB/sql", None, aborted, async move {
            if let Some(err) = self.encode_error {
                return Err(to_exception(
                    "encode sql argument failed",
                    sqlx::Error::Encode(err),
                ));
            }
            sqlx::query_as_with::<Postgres, T, _>(AssertSqlSafe(self.sql), self.args)
                .fetch_optional(pg_exec)
                .await
                .map_err(|err| to_exception("run sql failed", err))
        })
    }

    pub fn fetch_scalar<'e, E, T>(
        self,
        exec: E,
    ) -> impl Future<Output = Result<T, Exception>> + Send + 'e
    where
        'a: 'e,
        E: Executor<'e> + 'e,
        T: for<'r> Decode<'r, Postgres> + Type<Postgres> + Send + Unpin + 'e,
    {
        let (pg_exec, aborted) = exec.into_pg_executor();
        with_db_op("DB/sql", None, aborted, async move {
            if let Some(err) = self.encode_error {
                return Err(to_exception(
                    "encode sql argument failed",
                    sqlx::Error::Encode(err),
                ));
            }
            sqlx::query_scalar_with::<Postgres, T, _>(AssertSqlSafe(self.sql), self.args)
                .fetch_one(pg_exec)
                .await
                .map_err(|err| to_exception("run sql failed", err))
        })
    }

    pub fn fetch_scalar_optional<'e, E, T>(
        self,
        exec: E,
    ) -> impl Future<Output = Result<Option<T>, Exception>> + Send + 'e
    where
        'a: 'e,
        E: Executor<'e> + 'e,
        T: for<'r> Decode<'r, Postgres> + Type<Postgres> + Send + Unpin + 'e,
    {
        let (pg_exec, aborted) = exec.into_pg_executor();
        with_db_op("DB/sql", None, aborted, async move {
            if let Some(err) = self.encode_error {
                return Err(to_exception(
                    "encode sql argument failed",
                    sqlx::Error::Encode(err),
                ));
            }
            sqlx::query_scalar_with::<Postgres, T, _>(AssertSqlSafe(self.sql), self.args)
                .fetch_optional(pg_exec)
                .await
                .map_err(|err| to_exception("run sql failed", err))
        })
    }
}

pub fn raw(sql: &str) -> RawQuery<'_> {
    RawQuery::new(sql)
}

#[macro_export]
macro_rules! sql {
    ($sql:expr $(, $arg:expr)* $(,)?) => {{
        let query = $crate::db::__private::raw($sql);
        $(let query = query.bind($arg);)*
        query
    }};
}
