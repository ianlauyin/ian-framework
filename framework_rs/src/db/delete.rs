use std::marker::PhantomData;

use sqlx::{Postgres, QueryBuilder};

use super::error::map_query_error;
use super::executor::Executor;
use super::expr::{Condition, push_columns, push_ident};
use super::model::Model;
use super::select::push_where;
use crate::exception::Exception;

pub struct DeleteQuery<'a, M> {
    filters: Vec<Condition<'a>>,
    marker: PhantomData<fn() -> M>,
}

impl<'a, M: Model> DeleteQuery<'a, M> {
    pub(crate) const fn new() -> Self {
        Self {
            filters: Vec::new(),
            marker: PhantomData,
        }
    }

    pub fn filter(mut self, condition: Condition<'a>) -> Self {
        self.filters.push(condition);
        self
    }

    pub fn to_sql(self) -> String {
        self.build_delete(false).into_string()
    }

    pub async fn execute<'e, E>(self, exec: E) -> Result<u64, Exception>
    where
        E: Executor<'e>,
    {
        let mut builder = self.build_delete(false);
        let result = builder
            .build()
            .execute(exec.into_pg_executor())
            .await
            .map_err(map_query_error)?;
        Ok(result.rows_affected())
    }

    pub async fn returning_optional<'e, E>(self, exec: E) -> Result<Option<M>, Exception>
    where
        E: Executor<'e>,
    {
        let mut builder = self.build_delete(true);
        builder
            .build_query_as::<M>()
            .fetch_optional(exec.into_pg_executor())
            .await
            .map_err(map_query_error)
    }

    pub async fn returning_all<'e, E>(self, exec: E) -> Result<Vec<M>, Exception>
    where
        E: Executor<'e>,
    {
        let mut builder = self.build_delete(true);
        builder
            .build_query_as::<M>()
            .fetch_all(exec.into_pg_executor())
            .await
            .map_err(map_query_error)
    }

    fn build_delete(self, returning: bool) -> QueryBuilder<Postgres> {
        let mut builder = QueryBuilder::new("DELETE FROM ");
        push_ident(&mut builder, M::TABLE);
        push_where(&mut builder, self.filters);
        if returning {
            builder.push(" RETURNING ");
            push_columns(&mut builder, M::COLUMNS);
        }
        builder
    }
}
