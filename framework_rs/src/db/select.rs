use std::marker::PhantomData;

use futures_util::stream;
use futures_util::stream::BoxStream;
use futures_util::{StreamExt as _, TryStreamExt as _};
use sqlx::{Execute as _, Postgres, QueryBuilder};

use super::error::map_query_error;
use super::executor::Executor;
use super::expr::{Condition, Order, push_columns, push_ident};
use super::model::Model;
use crate::exception::Exception;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LockMode {
    ForUpdate,
    ForUpdateSkipLocked,
}

pub struct SelectQuery<'a, M> {
    distinct: bool,
    filters: Vec<Condition<'a>>,
    orders: Vec<Order>,
    limit: Option<i64>,
    offset: Option<i64>,
    lock: Option<LockMode>,
    marker: PhantomData<fn() -> M>,
}

impl<'a, M: Model> SelectQuery<'a, M> {
    pub(crate) const fn new() -> Self {
        Self {
            distinct: false,
            filters: Vec::new(),
            orders: Vec::new(),
            limit: None,
            offset: None,
            lock: None,
            marker: PhantomData,
        }
    }

    pub const fn distinct(mut self) -> Self {
        self.distinct = true;
        self
    }

    pub fn filter(mut self, condition: Condition<'a>) -> Self {
        self.filters.push(condition);
        self
    }

    pub fn order_by(mut self, order: Order) -> Self {
        self.orders.push(order);
        self
    }

    pub const fn limit(mut self, limit: i64) -> Self {
        self.limit = Some(limit);
        self
    }

    pub const fn offset(mut self, offset: i64) -> Self {
        self.offset = Some(offset);
        self
    }

    pub const fn for_update(mut self) -> Self {
        self.lock = Some(LockMode::ForUpdate);
        self
    }

    pub const fn for_update_skip_locked(mut self) -> Self {
        self.lock = Some(LockMode::ForUpdateSkipLocked);
        self
    }

    pub fn to_sql(self) -> String {
        self.build_select().into_string()
    }

    pub async fn fetch_all<'e, E>(self, exec: E) -> Result<Vec<M>, Exception>
    where
        E: Executor<'e>,
    {
        let mut builder = self.build_select();
        builder
            .build_query_as::<M>()
            .fetch_all(exec.into_pg_executor())
            .await
            .map_err(map_query_error)
    }

    pub async fn fetch_one<'e, E>(self, exec: E) -> Result<M, Exception>
    where
        E: Executor<'e>,
    {
        let mut builder = self.build_select();
        builder
            .build_query_as::<M>()
            .fetch_one(exec.into_pg_executor())
            .await
            .map_err(map_query_error)
    }

    pub async fn fetch_optional<'e, E>(self, exec: E) -> Result<Option<M>, Exception>
    where
        E: Executor<'e>,
    {
        let mut builder = self.build_select();
        builder
            .build_query_as::<M>()
            .fetch_optional(exec.into_pg_executor())
            .await
            .map_err(map_query_error)
    }

    pub async fn count<'e, E>(self, exec: E) -> Result<i64, Exception>
    where
        E: Executor<'e>,
    {
        let mut builder = QueryBuilder::new("SELECT COUNT(*) FROM ");
        push_ident(&mut builder, M::TABLE);
        push_where(&mut builder, self.filters);
        builder
            .build_query_scalar::<i64>()
            .fetch_one(exec.into_pg_executor())
            .await
            .map_err(map_query_error)
    }

    pub async fn exists<'e, E>(self, exec: E) -> Result<bool, Exception>
    where
        E: Executor<'e>,
    {
        let mut builder = QueryBuilder::new("SELECT EXISTS(SELECT 1 FROM ");
        push_ident(&mut builder, M::TABLE);
        push_where(&mut builder, self.filters);
        builder.push(")");
        builder
            .build_query_scalar::<bool>()
            .fetch_one(exec.into_pg_executor())
            .await
            .map_err(map_query_error)
    }

    pub fn fetch_stream<'e, E>(self, exec: E) -> BoxStream<'e, Result<M, Exception>>
    where
        E: Executor<'e> + Send + 'e,
        M: 'e,
    {
        let pg_exec = exec.into_pg_executor();
        let mut builder = self.build_select();
        let sql = builder.sql();
        let args = builder.build().take_arguments();
        match args {
            Ok(Some(args)) => sqlx::query_as_with::<Postgres, M, _>(sql, args)
                .fetch(pg_exec)
                .map_err(map_query_error)
                .boxed(),
            Ok(None) => sqlx::query_as::<Postgres, M>(sql)
                .fetch(pg_exec)
                .map_err(map_query_error)
                .boxed(),
            Err(err) => {
                stream::once(async move { Err(map_query_error(sqlx::Error::Encode(err))) }).boxed()
            }
        }
    }

    fn build_select(self) -> QueryBuilder<Postgres> {
        let mut builder = QueryBuilder::new(if self.distinct {
            "SELECT DISTINCT "
        } else {
            "SELECT "
        });
        push_columns(&mut builder, M::COLUMNS);
        builder.push(" FROM ");
        push_ident(&mut builder, M::TABLE);
        push_where(&mut builder, self.filters);
        if !self.orders.is_empty() {
            builder.push(" ORDER BY ");
            for (index, order) in self.orders.into_iter().enumerate() {
                if index > 0 {
                    builder.push(", ");
                }
                order.push_into(&mut builder);
            }
        }
        if let Some(limit) = self.limit {
            builder.push(" LIMIT ");
            builder.push_bind(limit);
        }
        if let Some(offset) = self.offset {
            builder.push(" OFFSET ");
            builder.push_bind(offset);
        }
        match self.lock {
            Some(LockMode::ForUpdate) => {
                builder.push(" FOR UPDATE");
            }
            Some(LockMode::ForUpdateSkipLocked) => {
                builder.push(" FOR UPDATE SKIP LOCKED");
            }
            None => {}
        }
        builder
    }
}

pub(crate) fn push_where(builder: &mut QueryBuilder<Postgres>, filters: Vec<Condition<'_>>) {
    if filters.is_empty() {
        return;
    }
    builder.push(" WHERE ");
    for (index, condition) in filters.into_iter().enumerate() {
        if index > 0 {
            builder.push(" AND ");
        }
        condition.push_into(builder);
    }
}
