use std::marker::PhantomData;

use sqlx::{Postgres, QueryBuilder};

use super::error::{invalid_query, map_query_error};
use super::executor::Executor;
use super::expr::{Assignment, Condition, push_columns, push_ident};
use super::model::Model;
use super::select::push_where;
use crate::exception::Exception;

pub struct UpdateQuery<'a, M> {
    assignments: Vec<Assignment<'a>>,
    filters: Vec<Condition<'a>>,
    marker: PhantomData<fn() -> M>,
}

impl<'a, M: Model> UpdateQuery<'a, M> {
    pub(crate) const fn new() -> Self {
        Self {
            assignments: Vec::new(),
            filters: Vec::new(),
            marker: PhantomData,
        }
    }

    pub fn set(mut self, assignment: Assignment<'a>) -> Self {
        self.assignments.push(assignment);
        self
    }

    pub fn filter(mut self, condition: Condition<'a>) -> Self {
        self.filters.push(condition);
        self
    }

    pub fn to_sql(self) -> Result<String, Exception> {
        Ok(self.build_update(false)?.into_string())
    }

    pub async fn execute<'e, E>(self, exec: E) -> Result<u64, Exception>
    where
        E: Executor<'e>,
    {
        let mut builder = self.build_update(false)?;
        let result = builder
            .build()
            .execute(exec.into_pg_executor())
            .await
            .map_err(map_query_error)?;
        Ok(result.rows_affected())
    }

    pub async fn returning_one<'e, E>(self, exec: E) -> Result<M, Exception>
    where
        E: Executor<'e>,
    {
        let mut builder = self.build_update(true)?;
        builder
            .build_query_as::<M>()
            .fetch_one(exec.into_pg_executor())
            .await
            .map_err(map_query_error)
    }

    pub async fn returning_optional<'e, E>(self, exec: E) -> Result<Option<M>, Exception>
    where
        E: Executor<'e>,
    {
        let mut builder = self.build_update(true)?;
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
        let mut builder = self.build_update(true)?;
        builder
            .build_query_as::<M>()
            .fetch_all(exec.into_pg_executor())
            .await
            .map_err(map_query_error)
    }

    fn build_update(self, returning: bool) -> Result<QueryBuilder<Postgres>, Exception> {
        if self.assignments.is_empty() {
            return Err(invalid_query("update requires at least one assignment"));
        }
        let mut builder = QueryBuilder::new("UPDATE ");
        push_ident(&mut builder, M::TABLE);
        builder.push(" SET ");
        for (index, assignment) in self.assignments.into_iter().enumerate() {
            if index > 0 {
                builder.push(", ");
            }
            assignment.push_set(&mut builder);
        }
        push_where(&mut builder, self.filters);
        if returning {
            builder.push(" RETURNING ");
            push_columns(&mut builder, M::COLUMNS);
        }
        Ok(builder)
    }
}
