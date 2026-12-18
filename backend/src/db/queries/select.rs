use super::push_where;
use super::track_db_query;
use crate::app_error::AppError;
use crate::db::builder::PgQueryBuilder;
use crate::db::error::to_exception;
use crate::db::executor::PostgresExecutor;
use crate::db::model::TableModel;
use crate::db::returning::Returning;
use crate::db::sql_expression::Condition;
use crate::db::sql_expression::IntoConditions;
use crate::db::sql_expression::OrderBy;
use crate::db::sql_expression::push_ident;
use crate::db::transaction::PostgresTransaction;

pub fn select_optional<'e, 'a, E, M, C, R>(
    exec: E,
    conditions: C,
    returns: R,
) -> impl Future<Output = Result<Option<R::Output>, AppError>> + Send + 'e
where
    E: PostgresExecutor<'e> + 'e,
    M: TableModel,
    C: IntoConditions<'a, M>,
    R: Returning<M>,
    R::Output: 'e,
{
    let query = build_select::<M>(&returns, conditions.into_conditions(), &[], Some(1), false)
        .build_query_as::<R::Output>();
    let (pg_exec, aborted) = exec.into_pg_executor();
    track_db_query("DB/select_one", Some(M::TABLE), aborted, async move {
        query?
            .fetch_optional(pg_exec)
            .await
            .map_err(|err| to_exception("select row failed", err))
    })
}

pub fn select_optional_for_update<'e, 'a, M, C, R>(
    tx: &'e mut PostgresTransaction<'_>,
    conditions: C,
    returns: R,
) -> impl Future<Output = Result<Option<R::Output>, AppError>> + Send + 'e
where
    M: TableModel,
    C: IntoConditions<'a, M>,
    R: Returning<M>,
    R::Output: 'e,
{
    let query = build_select::<M>(&returns, conditions.into_conditions(), &[], Some(1), true)
        .build_query_as::<R::Output>();
    let (pg_exec, aborted) = tx.into_pg_executor();
    track_db_query(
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

pub fn select_all<'e, 'a, E, M, C, R, const N: usize>(
    exec: E,
    conditions: C,
    orders: [OrderBy<M>; N],
    limit: Option<i64>,
    returns: R,
) -> impl Future<Output = Result<Vec<R::Output>, AppError>> + Send + 'e
where
    E: PostgresExecutor<'e> + 'e,
    M: TableModel,
    C: IntoConditions<'a, M>,
    R: Returning<M>,
    R::Output: 'e,
{
    let query = build_select::<M>(
        &returns,
        conditions.into_conditions(),
        &orders,
        limit,
        false,
    )
    .build_query_as::<R::Output>();
    let (pg_exec, aborted) = exec.into_pg_executor();
    track_db_query("DB/select_all", Some(M::TABLE), aborted, async move {
        query?
            .fetch_all(pg_exec)
            .await
            .map_err(|err| to_exception("select rows failed", err))
    })
}

pub fn select_all_for_update<'e, 'a, M, C, R, const N: usize>(
    tx: &'e mut PostgresTransaction<'_>,
    conditions: C,
    orders: [OrderBy<M>; N],
    limit: Option<i64>,
    returns: R,
) -> impl Future<Output = Result<Vec<R::Output>, AppError>> + Send + 'e
where
    M: TableModel,
    C: IntoConditions<'a, M>,
    R: Returning<M>,
    R::Output: 'e,
{
    let query = build_select::<M>(&returns, conditions.into_conditions(), &orders, limit, true)
        .build_query_as::<R::Output>();
    let (pg_exec, aborted) = tx.into_pg_executor();
    track_db_query(
        "DB/select_all_for_update",
        Some(M::TABLE),
        aborted,
        async move {
            query?
                .fetch_all(pg_exec)
                .await
                .map_err(|err| to_exception("select rows failed", err))
        },
    )
}

fn build_select<M: TableModel>(
    returns: &impl Returning<M>,
    filters: Vec<Condition<'_, M>>,
    orders: &[OrderBy<M>],
    limit: Option<i64>,
    for_update: bool,
) -> PgQueryBuilder {
    let mut builder = PgQueryBuilder::new("SELECT ");
    returns.push_columns(&mut builder);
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
