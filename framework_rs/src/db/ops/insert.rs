mod build;

use std::slice;

use sqlx::Postgres;
use sqlx::postgres::PgArguments;
use sqlx::query::QueryAs;

use super::push_returning;
use super::with_db_op;
use build::build_conflict_returning;
use build::build_insert;
use build::build_insert_batch;

use crate::db::connection::executor::Executor;
use crate::db::error::to_exception;
use crate::db::model::Model;
use crate::db::query::builder::PgQueryBuilder;
use crate::db::query::returning::Returning;
use crate::exception::Exception;

#[doc(hidden)]
#[macro_export]
macro_rules! __db_conflict {
    (ignore) => {
        $crate::db::__private::Conflict::Ignore
    };
    (replace) => {
        $crate::db::__private::Conflict::Replace
    };
}

#[macro_export]
macro_rules! insert {
    ($exec:expr, $model:expr, on_conflict = $conflict:ident, conflict_returns = $($returns:tt)+) => {
        $crate::db::__private::insert_conflict_returning(
            $exec,
            $model,
            $crate::__db_conflict!($conflict),
            $crate::__db_returns!($($returns)+),
        )
    };
    ($exec:expr, $model:expr, on_conflict = ignore, returns = $($returns:tt)+) => {
        $crate::db::__private::insert_ignore($exec, $model, $crate::__db_returns!($($returns)+))
    };
    ($exec:expr, $model:expr, on_conflict = ignore $(,)?) => {
        $crate::db::__private::insert_ignore($exec, $model, $crate::__db_returns!())
    };
    ($exec:expr, $model:expr, on_conflict = replace, returns = $($returns:tt)+) => {
        $crate::db::__private::insert(
            $exec,
            $model,
            $crate::db::__private::Conflict::Replace,
            $crate::__db_returns!($($returns)+),
        )
    };
    ($exec:expr, $model:expr, on_conflict = replace $(,)?) => {
        $crate::db::__private::insert(
            $exec,
            $model,
            $crate::db::__private::Conflict::Replace,
            $crate::__db_returns!(),
        )
    };
    ($exec:expr, $model:expr, returns = $($returns:tt)+) => {
        $crate::db::__private::insert(
            $exec,
            $model,
            $crate::db::__private::Conflict::Error,
            $crate::__db_returns!($($returns)+),
        )
    };
    ($exec:expr, $model:expr $(,)?) => {
        $crate::db::__private::insert(
            $exec,
            $model,
            $crate::db::__private::Conflict::Error,
            $crate::__db_returns!(),
        )
    };
}

#[macro_export]
macro_rules! insert_batch {
    ($exec:expr, $models:expr, on_conflict = $conflict:ident, conflict_returns = $($returns:tt)+) => {
        $crate::db::__private::insert_batch_conflict_returning(
            $exec,
            $models,
            $crate::__db_conflict!($conflict),
            $crate::__db_returns!($($returns)+),
        )
    };
    ($exec:expr, $models:expr, on_conflict = $conflict:ident, returns = $($returns:tt)+) => {
        $crate::db::__private::insert_batch_returning(
            $exec,
            $models,
            $crate::__db_conflict!($conflict),
            $crate::__db_returns!($($returns)+),
        )
    };
    ($exec:expr, $models:expr, on_conflict = $conflict:ident $(,)?) => {
        $crate::db::__private::insert_batch($exec, $models, $crate::__db_conflict!($conflict))
    };
    ($exec:expr, $models:expr, returns = $($returns:tt)+) => {
        $crate::db::__private::insert_batch_returning(
            $exec,
            $models,
            $crate::db::__private::Conflict::Error,
            $crate::__db_returns!($($returns)+),
        )
    };
    ($exec:expr, $models:expr $(,)?) => {
        $crate::db::__private::insert_batch(
            $exec,
            $models,
            $crate::db::__private::Conflict::Error,
        )
    };
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Conflict {
    Error,
    Ignore,
    Replace,
}

pub fn insert<'e, E, M, R>(
    exec: E,
    model: &M,
    conflict: Conflict,
    returns: R,
) -> impl Future<Output = Result<R::Output, Exception>> + Send + 'e
where
    E: Executor<'e> + 'e,
    M: Model,
    R: Returning<M>,
    R::Output: 'e,
{
    let query = build_insert(model, conflict, &returns)
        .and_then(PgQueryBuilder::build_query_as::<R::Output>);
    let (pg_exec, aborted) = exec.into_pg_executor();
    with_db_op("DB/insert", Some(M::TABLE), aborted, async move {
        query?
            .fetch_one(pg_exec)
            .await
            .map_err(|err| to_exception("insert row failed", err))
    })
}

pub fn insert_ignore<'e, E, M, R>(
    exec: E,
    model: &M,
    returns: R,
) -> impl Future<Output = Result<Option<R::Output>, Exception>> + Send + 'e
where
    E: Executor<'e> + 'e,
    M: Model,
    R: Returning<M>,
    R::Output: 'e,
{
    let query = build_insert(model, Conflict::Ignore, &returns)
        .and_then(PgQueryBuilder::build_query_as::<R::Output>);
    let (pg_exec, aborted) = exec.into_pg_executor();
    with_db_op("DB/insert", Some(M::TABLE), aborted, async move {
        query?
            .fetch_optional(pg_exec)
            .await
            .map_err(|err| to_exception("insert row failed", err))
    })
}

pub fn insert_conflict_returning<'e, E, M, R>(
    exec: E,
    model: &M,
    conflict: Conflict,
    conflict_returns: R,
) -> impl Future<Output = Result<Option<R::Output>, Exception>> + Send + 'e
where
    E: Executor<'e> + 'e,
    M: Model,
    R: Returning<M>,
    R::Output: 'e,
{
    let query = build_conflict_returning(slice::from_ref(model), conflict, &conflict_returns)
        .and_then(PgQueryBuilder::build_query_as::<R::Output>);
    let (pg_exec, aborted) = exec.into_pg_executor();
    with_db_op("DB/insert", Some(M::TABLE), aborted, async move {
        query?
            .fetch_optional(pg_exec)
            .await
            .map_err(|err| to_exception("insert row failed", err))
    })
}

pub fn insert_batch<'e, E, M>(
    exec: E,
    models: &[M],
    conflict: Conflict,
) -> impl Future<Output = Result<u64, Exception>> + Send + 'e
where
    E: Executor<'e> + 'e,
    M: Model,
{
    let query = if models.is_empty() {
        Ok(None)
    } else {
        build_insert_batch(models, conflict)
            .and_then(PgQueryBuilder::build)
            .map(Some)
    };
    let (pg_exec, aborted) = exec.into_pg_executor();
    with_db_op("DB/insert_batch", Some(M::TABLE), aborted, async move {
        let Some(query) = query? else {
            return Ok(0);
        };
        let result = query
            .execute(pg_exec)
            .await
            .map_err(|err| to_exception("insert rows failed", err))?;
        Ok(result.rows_affected())
    })
}

pub fn insert_batch_returning<'e, E, M, R>(
    exec: E,
    models: &[M],
    conflict: Conflict,
    returns: R,
) -> impl Future<Output = Result<Vec<R::Output>, Exception>> + Send + 'e
where
    E: Executor<'e> + 'e,
    M: Model,
    R: Returning<M>,
    R::Output: 'e,
{
    let query = if models.is_empty() {
        Ok(None)
    } else {
        build_insert_batch(models, conflict)
            .map(|builder| push_returning(builder, &returns))
            .and_then(PgQueryBuilder::build_query_as::<R::Output>)
            .map(Some)
    };
    fetch_batch::<E, M, R>(exec, query)
}

pub fn insert_batch_conflict_returning<'e, E, M, R>(
    exec: E,
    models: &[M],
    conflict: Conflict,
    conflict_returns: R,
) -> impl Future<Output = Result<Vec<R::Output>, Exception>> + Send + 'e
where
    E: Executor<'e> + 'e,
    M: Model,
    R: Returning<M>,
    R::Output: 'e,
{
    let query = if models.is_empty() {
        Ok(None)
    } else {
        build_conflict_returning(models, conflict, &conflict_returns)
            .and_then(PgQueryBuilder::build_query_as::<R::Output>)
            .map(Some)
    };
    fetch_batch::<E, M, R>(exec, query)
}

type BatchQuery<O> = Option<QueryAs<'static, Postgres, O, PgArguments>>;

fn fetch_batch<'e, E, M, R>(
    exec: E,
    query: Result<BatchQuery<R::Output>, Exception>,
) -> impl Future<Output = Result<Vec<R::Output>, Exception>> + Send + 'e
where
    E: Executor<'e> + 'e,
    M: Model,
    R: Returning<M>,
    R::Output: 'e,
{
    let (pg_exec, aborted) = exec.into_pg_executor();
    with_db_op("DB/insert_batch", Some(M::TABLE), aborted, async move {
        let Some(query) = query? else {
            return Ok(Vec::new());
        };
        query
            .fetch_all(pg_exec)
            .await
            .map_err(|err| to_exception("insert rows failed", err))
    })
}
