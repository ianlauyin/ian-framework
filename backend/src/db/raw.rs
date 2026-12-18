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

use super::error::to_exception;
use super::executor::PostgresExecutor;
use super::queries::track_db_query;
use crate::app_error::AppError;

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

    pub fn execute<'e, E>(self, exec: E) -> impl Future<Output = Result<u64, AppError>> + Send + 'e
    where
        'a: 'e,
        E: PostgresExecutor<'e> + 'e,
    {
        let (pg_exec, aborted) = exec.into_pg_executor();
        track_db_query("DB/sql", None, aborted, async move {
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
    ) -> impl Future<Output = Result<Vec<T>, AppError>> + Send + 'e
    where
        'a: 'e,
        E: PostgresExecutor<'e> + 'e,
        T: for<'r> FromRow<'r, PgRow> + Send + Unpin + 'e,
    {
        let (pg_exec, aborted) = exec.into_pg_executor();
        track_db_query("DB/sql", None, aborted, async move {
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
    ) -> impl Future<Output = Result<T, AppError>> + Send + 'e
    where
        'a: 'e,
        E: PostgresExecutor<'e> + 'e,
        T: for<'r> FromRow<'r, PgRow> + Send + Unpin + 'e,
    {
        let (pg_exec, aborted) = exec.into_pg_executor();
        track_db_query("DB/sql", None, aborted, async move {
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
    ) -> impl Future<Output = Result<Option<T>, AppError>> + Send + 'e
    where
        'a: 'e,
        E: PostgresExecutor<'e> + 'e,
        T: for<'r> FromRow<'r, PgRow> + Send + Unpin + 'e,
    {
        let (pg_exec, aborted) = exec.into_pg_executor();
        track_db_query("DB/sql", None, aborted, async move {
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
    ) -> impl Future<Output = Result<T, AppError>> + Send + 'e
    where
        'a: 'e,
        E: PostgresExecutor<'e> + 'e,
        T: for<'r> Decode<'r, Postgres> + Type<Postgres> + Send + Unpin + 'e,
    {
        let (pg_exec, aborted) = exec.into_pg_executor();
        track_db_query("DB/sql", None, aborted, async move {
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
    ) -> impl Future<Output = Result<Option<T>, AppError>> + Send + 'e
    where
        'a: 'e,
        E: PostgresExecutor<'e> + 'e,
        T: for<'r> Decode<'r, Postgres> + Type<Postgres> + Send + Unpin + 'e,
    {
        let (pg_exec, aborted) = exec.into_pg_executor();
        track_db_query("DB/sql", None, aborted, async move {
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
