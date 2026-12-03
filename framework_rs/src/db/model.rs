use sqlx::postgres::PgRow;
use sqlx::query_builder::Separated;
use sqlx::{FromRow, Postgres, QueryBuilder};

use super::delete::DeleteQuery;
use super::error::{invalid_query, map_query_error};
use super::executor::Executor;
use super::expr::{push_columns, push_ident};
use super::insert::{InsertQuery, ValuesInsert};
use super::select::SelectQuery;
use super::update::UpdateQuery;
use crate::exception::Exception;

pub trait Model: Sized + Send + Unpin + for<'r> FromRow<'r, PgRow> {
    type Columns: Copy;
    type PrimaryKey: Send;

    const TABLE: &'static str;
    const COLUMNS: &'static [&'static str];
    const PRIMARY_KEY: &'static [&'static str];
    const INSERT_COLUMNS: &'static [&'static str];
    const COL: Self::Columns;

    fn push_insert_values(&self, separated: &mut Separated<'_, Postgres, &'static str>);

    fn push_pk_filter(pk: Self::PrimaryKey, builder: &mut QueryBuilder<Postgres>);

    fn select<'a>() -> SelectQuery<'a, Self> {
        SelectQuery::new()
    }

    fn insert(model: &Self) -> InsertQuery<'_, Self> {
        InsertQuery::from_model(model)
    }

    fn insert_many(models: &[Self]) -> InsertQuery<'_, Self> {
        InsertQuery::from_models(models)
    }

    fn insert_values<'a>() -> InsertQuery<'a, Self, ValuesInsert> {
        InsertQuery::from_values()
    }

    fn update<'a>() -> UpdateQuery<'a, Self> {
        UpdateQuery::new()
    }

    fn delete<'a>() -> DeleteQuery<'a, Self> {
        DeleteQuery::new()
    }

    fn find_by_pk<'e, E>(
        exec: E,
        pk: Self::PrimaryKey,
    ) -> impl Future<Output = Result<Option<Self>, Exception>> + Send
    where
        E: Executor<'e> + Send,
        Self::PrimaryKey: 'e,
    {
        async move {
            if Self::PRIMARY_KEY.is_empty() {
                return Err(invalid_query("model has no primary key"));
            }
            let mut builder = QueryBuilder::new("SELECT ");
            push_columns(&mut builder, Self::COLUMNS);
            builder.push(" FROM ");
            push_ident(&mut builder, Self::TABLE);
            builder.push(" WHERE ");
            Self::push_pk_filter(pk, &mut builder);
            builder
                .build_query_as::<Self>()
                .fetch_optional(exec.into_pg_executor())
                .await
                .map_err(map_query_error)
        }
    }

    fn delete_by_pk<'e, E>(
        exec: E,
        pk: Self::PrimaryKey,
    ) -> impl Future<Output = Result<bool, Exception>> + Send
    where
        E: Executor<'e> + Send,
        Self::PrimaryKey: 'e,
    {
        async move {
            if Self::PRIMARY_KEY.is_empty() {
                return Err(invalid_query("model has no primary key"));
            }
            let mut builder = QueryBuilder::new("DELETE FROM ");
            push_ident(&mut builder, Self::TABLE);
            builder.push(" WHERE ");
            Self::push_pk_filter(pk, &mut builder);
            let result = builder
                .build()
                .execute(exec.into_pg_executor())
                .await
                .map_err(map_query_error)?;
            Ok(result.rows_affected() > 0)
        }
    }
}
