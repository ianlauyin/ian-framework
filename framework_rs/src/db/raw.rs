use sqlx::error::BoxDynError;
use sqlx::postgres::{PgArguments, PgRow};
use sqlx::{Arguments as _, AssertSqlSafe, Decode, Encode, FromRow, Postgres, Type};

use super::error::map_query_error;
use super::executor::Executor;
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

    pub async fn execute<'e, E>(self, exec: E) -> Result<u64, Exception>
    where
        E: Executor<'e>,
    {
        if let Some(err) = self.encode_error {
            return Err(map_query_error(sqlx::Error::Encode(err)));
        }
        let result = sqlx::query_with(AssertSqlSafe(self.sql), self.args)
            .execute(exec.into_pg_executor())
            .await
            .map_err(map_query_error)?;
        Ok(result.rows_affected())
    }

    pub async fn fetch_all<'e, E, T>(self, exec: E) -> Result<Vec<T>, Exception>
    where
        E: Executor<'e>,
        T: for<'r> FromRow<'r, PgRow> + Send + Unpin,
    {
        if let Some(err) = self.encode_error {
            return Err(map_query_error(sqlx::Error::Encode(err)));
        }
        sqlx::query_as_with::<Postgres, T, _>(AssertSqlSafe(self.sql), self.args)
            .fetch_all(exec.into_pg_executor())
            .await
            .map_err(map_query_error)
    }

    pub async fn fetch_one<'e, E, T>(self, exec: E) -> Result<T, Exception>
    where
        E: Executor<'e>,
        T: for<'r> FromRow<'r, PgRow> + Send + Unpin,
    {
        if let Some(err) = self.encode_error {
            return Err(map_query_error(sqlx::Error::Encode(err)));
        }
        sqlx::query_as_with::<Postgres, T, _>(AssertSqlSafe(self.sql), self.args)
            .fetch_one(exec.into_pg_executor())
            .await
            .map_err(map_query_error)
    }

    pub async fn fetch_optional<'e, E, T>(self, exec: E) -> Result<Option<T>, Exception>
    where
        E: Executor<'e>,
        T: for<'r> FromRow<'r, PgRow> + Send + Unpin,
    {
        if let Some(err) = self.encode_error {
            return Err(map_query_error(sqlx::Error::Encode(err)));
        }
        sqlx::query_as_with::<Postgres, T, _>(AssertSqlSafe(self.sql), self.args)
            .fetch_optional(exec.into_pg_executor())
            .await
            .map_err(map_query_error)
    }

    pub async fn fetch_scalar<'e, E, T>(self, exec: E) -> Result<T, Exception>
    where
        E: Executor<'e>,
        T: for<'r> Decode<'r, Postgres> + Type<Postgres> + Send + Unpin,
    {
        if let Some(err) = self.encode_error {
            return Err(map_query_error(sqlx::Error::Encode(err)));
        }
        sqlx::query_scalar_with::<Postgres, T, _>(AssertSqlSafe(self.sql), self.args)
            .fetch_one(exec.into_pg_executor())
            .await
            .map_err(map_query_error)
    }

    pub async fn fetch_scalar_optional<'e, E, T>(self, exec: E) -> Result<Option<T>, Exception>
    where
        E: Executor<'e>,
        T: for<'r> Decode<'r, Postgres> + Type<Postgres> + Send + Unpin,
    {
        if let Some(err) = self.encode_error {
            return Err(map_query_error(sqlx::Error::Encode(err)));
        }
        sqlx::query_scalar_with::<Postgres, T, _>(AssertSqlSafe(self.sql), self.args)
            .fetch_optional(exec.into_pg_executor())
            .await
            .map_err(map_query_error)
    }
}

pub fn raw(sql: &str) -> RawQuery<'_> {
    RawQuery::new(sql)
}
