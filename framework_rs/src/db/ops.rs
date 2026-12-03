use std::time::{Duration, Instant};

use sqlx::Acquire as _;

use super::builder::PgQueryBuilder;
use super::error::{DB_INVALID_QUERY, DB_NOT_FOUND, to_exception};
use super::executor::Executor;
use super::expr::{
    Assignment, Condition, IntoAssignments, IntoConditions, Order, push_columns, push_ident,
};
use super::model::Model;
use super::tx::Tx;
use crate::exception;
use crate::exception::Exception;
use crate::logging::request_scope::{OpKind, record_op};

const DB_SLOW: Duration = Duration::from_millis(500);
const MAX_BINDS: usize = u16::MAX as usize;

pub fn select_one<'e, 'a, E, M, C>(
    exec: E,
    conditions: C,
) -> impl Future<Output = Result<Option<M>, Exception>> + Send + 'e
where
    E: Executor<'e> + 'e,
    M: Model + 'e,
    C: IntoConditions<'a, M>,
{
    let query =
        build_select::<M>(conditions.into_conditions(), &[], Some(1), false).build_query_as::<M>();
    let (pg_exec, aborted) = exec.into_pg_executor();
    with_db_op("DB/select_one", Some(M::TABLE), aborted, async move {
        query?
            .fetch_optional(pg_exec)
            .await
            .map_err(|err| to_exception("select row failed", err))
    })
}

pub fn select_one_for_update<'e, 'a, M, C>(
    tx: &'e mut Tx<'_>,
    conditions: C,
) -> impl Future<Output = Result<Option<M>, Exception>> + Send + 'e
where
    M: Model + 'e,
    C: IntoConditions<'a, M>,
{
    let query =
        build_select::<M>(conditions.into_conditions(), &[], Some(1), true).build_query_as::<M>();
    let (pg_exec, aborted) = tx.into_pg_executor();
    with_db_op(
        "DB/select_one_for_update",
        Some(M::TABLE),
        aborted,
        async move {
            query?
                .fetch_optional(pg_exec)
                .await
                .map_err(|err| to_exception("select row failed", err))
        },
    )
}

pub fn select_all<'e, 'a, E, M, C, const N: usize>(
    exec: E,
    conditions: C,
    orders: [Order<M>; N],
    limit: Option<i64>,
) -> impl Future<Output = Result<Vec<M>, Exception>> + Send + 'e
where
    E: Executor<'e> + 'e,
    M: Model + 'e,
    C: IntoConditions<'a, M>,
{
    let query = build_select::<M>(conditions.into_conditions(), &orders, limit, false)
        .build_query_as::<M>();
    let (pg_exec, aborted) = exec.into_pg_executor();
    with_db_op("DB/select_all", Some(M::TABLE), aborted, async move {
        query?
            .fetch_all(pg_exec)
            .await
            .map_err(|err| to_exception("select rows failed", err))
    })
}

pub fn insert<'e, E, M>(
    exec: E,
    model: &M,
) -> impl Future<Output = Result<M, Exception>> + Send + 'e
where
    E: Executor<'e> + 'e,
    M: Model + 'e,
{
    let query = build_insert(model, false).build_query_as::<M>();
    let (pg_exec, aborted) = exec.into_pg_executor();
    with_db_op("DB/insert", Some(M::TABLE), aborted, async move {
        query?
            .fetch_one(pg_exec)
            .await
            .map_err(|err| to_exception("insert row failed", err))
    })
}

pub fn insert_or_ignore<'e, E, M>(
    exec: E,
    model: &M,
) -> impl Future<Output = Result<Option<M>, Exception>> + Send + 'e
where
    E: Executor<'e> + 'e,
    M: Model + 'e,
{
    let query = build_insert(model, true).build_query_as::<M>();
    let (pg_exec, aborted) = exec.into_pg_executor();
    with_db_op("DB/insert_or_ignore", Some(M::TABLE), aborted, async move {
        query?
            .fetch_optional(pg_exec)
            .await
            .map_err(|err| to_exception("insert row failed", err))
    })
}

pub fn insert_batch<'e, E, M>(
    exec: E,
    models: &[M],
) -> impl Future<Output = Result<u64, Exception>> + Send + 'e
where
    E: Executor<'e> + 'e,
    E::Inner: Send,
    M: Model,
{
    let rows_per_query = MAX_BINDS / M::INSERT_COLUMNS.len().max(1);
    let queries = models
        .chunks(rows_per_query)
        .map(|chunk| build_insert_batch(chunk).and_then(PgQueryBuilder::build))
        .collect::<Result<Vec<_>, _>>();
    let (pg_exec, aborted) = exec.into_pg_executor();
    let aborted = aborted.filter(|_| models.len() <= rows_per_query);
    with_db_op("DB/insert_batch", Some(M::TABLE), aborted, async move {
        let mut queries = queries?;
        let Some(last) = queries.pop() else {
            return Ok(0);
        };
        if queries.is_empty() {
            let result = last
                .execute(pg_exec)
                .await
                .map_err(|err| to_exception("insert rows failed", err))?;
            return Ok(result.rows_affected());
        }
        let mut tx = pg_exec
            .begin()
            .await
            .map_err(|err| to_exception("begin transaction failed", err))?;
        let mut rows = 0;
        for query in queries.into_iter().chain([last]) {
            let result = query
                .execute(&mut *tx)
                .await
                .map_err(|err| to_exception("insert rows failed", err))?;
            rows += result.rows_affected();
        }
        tx.commit()
            .await
            .map_err(|err| to_exception("commit transaction failed", err))?;
        Ok(rows)
    })
}

pub fn update<'e, 'a, E, M, C, A>(
    exec: E,
    conditions: C,
    assignments: A,
) -> impl Future<Output = Result<u64, Exception>> + Send + 'e
where
    E: Executor<'e> + 'e,
    M: Model,
    C: IntoConditions<'a, M>,
    A: IntoAssignments<'a, M>,
{
    let query = build_update::<M>(conditions.into_conditions(), assignments.into_assignments())
        .and_then(PgQueryBuilder::build);
    let (pg_exec, aborted) = exec.into_pg_executor();
    with_db_op("DB/update", Some(M::TABLE), aborted, async move {
        let result = query?
            .execute(pg_exec)
            .await
            .map_err(|err| to_exception("update rows failed", err))?;
        Ok(result.rows_affected())
    })
}

pub fn delete<'e, 'a, E, M, C>(
    exec: E,
    conditions: C,
) -> impl Future<Output = Result<u64, Exception>> + Send + 'e
where
    E: Executor<'e> + 'e,
    M: Model,
    C: IntoConditions<'a, M>,
{
    let query = build_delete::<M>(conditions.into_conditions()).and_then(PgQueryBuilder::build);
    let (pg_exec, aborted) = exec.into_pg_executor();
    with_db_op("DB/delete", Some(M::TABLE), aborted, async move {
        let result = query?
            .execute(pg_exec)
            .await
            .map_err(|err| to_exception("delete rows failed", err))?;
        Ok(result.rows_affected())
    })
}

pub(super) async fn with_db_op<T>(
    action: &'static str,
    table: Option<&'static str>,
    aborted: Option<&mut bool>,
    work: impl Future<Output = Result<T, Exception>>,
) -> Result<T, Exception> {
    let result = with_db_log(action, table, work).await;
    if let (Err(err), Some(aborted)) = (&result, aborted)
        && !matches!(err.code(), DB_NOT_FOUND | DB_INVALID_QUERY)
    {
        *aborted = true;
    }
    result
}

pub(super) async fn with_db_log<T>(
    action: &'static str,
    table: Option<&'static str>,
    work: impl Future<Output = Result<T, Exception>>,
) -> Result<T, Exception> {
    let started = Instant::now();
    let result = work.await;
    record_op(
        OpKind::Db,
        action,
        table,
        &result,
        started.elapsed(),
        DB_SLOW,
    );
    result
}

fn build_select<M: Model>(
    filters: Vec<Condition<'_, M>>,
    orders: &[Order<M>],
    limit: Option<i64>,
    for_update: bool,
) -> PgQueryBuilder {
    let mut builder = PgQueryBuilder::new("SELECT ");
    push_columns(&mut builder, M::COLUMNS);
    builder.push(" FROM ");
    push_ident(&mut builder, M::TABLE);
    push_where(&mut builder, filters);
    for (index, order) in orders.iter().enumerate() {
        builder.push(if index == 0 { " ORDER BY " } else { ", " });
        order.push_into(&mut builder);
    }
    if let Some(limit) = limit {
        builder.push(" LIMIT ");
        builder.push_bind(limit);
    }
    if for_update {
        builder.push(" FOR UPDATE");
    }
    builder
}

fn build_insert<M: Model>(model: &M, ignore_conflict: bool) -> PgQueryBuilder {
    let mut builder = PgQueryBuilder::new("INSERT INTO ");
    push_ident(&mut builder, M::TABLE);
    if M::INSERT_COLUMNS.is_empty() {
        builder.push(" DEFAULT VALUES");
    } else {
        builder.push(" (");
        push_columns(&mut builder, M::INSERT_COLUMNS);
        builder.push(") VALUES (");
        let mut separated = builder.separated(", ");
        model.push_insert_values(&mut separated);
        builder.push(")");
    }
    if ignore_conflict {
        builder.push(" ON CONFLICT DO NOTHING");
    }
    builder.push(" RETURNING ");
    push_columns(&mut builder, M::COLUMNS);
    builder
}

fn build_insert_batch<M: Model>(models: &[M]) -> Result<PgQueryBuilder, Exception> {
    if M::INSERT_COLUMNS.is_empty() {
        return Err(exception!(
            code = DB_INVALID_QUERY,
            "insert_batch requires at least one non-generated column"
        ));
    }
    let mut builder = PgQueryBuilder::new("INSERT INTO ");
    push_ident(&mut builder, M::TABLE);
    builder.push(" (");
    push_columns(&mut builder, M::INSERT_COLUMNS);
    builder.push(") VALUES ");
    for (index, model) in models.iter().enumerate() {
        if index > 0 {
            builder.push(", ");
        }
        builder.push("(");
        let mut separated = builder.separated(", ");
        model.push_insert_values(&mut separated);
        builder.push(")");
    }
    Ok(builder)
}

fn build_update<M: Model>(
    filters: Vec<Condition<'_, M>>,
    assignments: Vec<Assignment<'_, M>>,
) -> Result<PgQueryBuilder, Exception> {
    if filters.is_empty() {
        return Err(exception!(
            code = DB_INVALID_QUERY,
            "update requires at least one condition"
        ));
    }
    if assignments.is_empty() {
        return Err(exception!(
            code = DB_INVALID_QUERY,
            "update requires at least one assignment"
        ));
    }
    let mut builder = PgQueryBuilder::new("UPDATE ");
    push_ident(&mut builder, M::TABLE);
    builder.push(" SET ");
    for (index, assignment) in assignments.into_iter().enumerate() {
        if index > 0 {
            builder.push(", ");
        }
        assignment.push_set(&mut builder);
    }
    push_where(&mut builder, filters);
    Ok(builder)
}

fn build_delete<M: Model>(filters: Vec<Condition<'_, M>>) -> Result<PgQueryBuilder, Exception> {
    if filters.is_empty() {
        return Err(exception!(
            code = DB_INVALID_QUERY,
            "delete requires at least one condition"
        ));
    }
    let mut builder = PgQueryBuilder::new("DELETE FROM ");
    push_ident(&mut builder, M::TABLE);
    push_where(&mut builder, filters);
    Ok(builder)
}

fn push_where<M>(builder: &mut PgQueryBuilder, filters: Vec<Condition<'_, M>>) {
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
