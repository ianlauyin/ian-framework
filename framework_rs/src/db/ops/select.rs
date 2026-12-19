use super::push_where;
use super::with_db_op;
use crate::db::connection::executor::Executor;
use crate::db::connection::tx::Tx;
use crate::db::error::to_exception;
use crate::db::expr::condition::Condition;
use crate::db::expr::condition::IntoConditions;
use crate::db::expr::order::Order;
use crate::db::model::Model;
use crate::db::query::builder::PgQueryBuilder;
use crate::db::query::builder::push_ident;
use crate::db::query::returning::Returning;
use crate::exception::Exception;

#[macro_export]
macro_rules! select_one {
    ($exec:expr, &[$($cond:expr),* $(,)?], returns = $($returns:tt)+) => {
        $crate::db::__private::select_one($exec, [$($cond),*], $crate::__db_returns!($($returns)+))
    };
    ($exec:expr, $cond:expr, returns = $($returns:tt)+) => {
        $crate::db::__private::select_one($exec, $cond, $crate::__db_returns!($($returns)+))
    };
    ($exec:expr, &[$($cond:expr),* $(,)?] $(,)?) => {
        $crate::db::__private::select_one($exec, [$($cond),*], $crate::__db_returns!())
    };
    ($exec:expr, $cond:expr $(,)?) => {
        $crate::db::__private::select_one($exec, $cond, $crate::__db_returns!())
    };
}

#[macro_export]
macro_rules! select_one_for_update {
    ($tx:expr, &[$($cond:expr),* $(,)?], returns = $($returns:tt)+) => {
        $crate::db::__private::select_one_for_update(
            $tx,
            [$($cond),*],
            $crate::__db_returns!($($returns)+),
        )
    };
    ($tx:expr, $cond:expr, returns = $($returns:tt)+) => {
        $crate::db::__private::select_one_for_update(
            $tx,
            $cond,
            $crate::__db_returns!($($returns)+),
        )
    };
    ($tx:expr, &[$($cond:expr),* $(,)?] $(,)?) => {
        $crate::db::__private::select_one_for_update($tx, [$($cond),*], $crate::__db_returns!())
    };
    ($tx:expr, $cond:expr $(,)?) => {
        $crate::db::__private::select_one_for_update($tx, $cond, $crate::__db_returns!())
    };
}

#[macro_export]
macro_rules! select_all {
    (@limit) => {
        ::core::option::Option::None
    };
    (@limit $limit:expr) => {
        ::core::option::Option::Some($limit)
    };
    (
        $exec:expr,
        &[$($cond:expr),* $(,)?]
        $(, order_by = &[$($order:expr),* $(,)?])?
        $(, limit = $limit:expr)?
        , returns = $($returns:tt)+
    ) => {
        $crate::db::__private::select_all(
            $exec,
            [$($cond),*],
            [$($($order),*)?],
            $crate::select_all!(@limit $($limit)?),
            $crate::__db_returns!($($returns)+),
        )
    };
    (
        $exec:expr,
        $cond:expr
        $(, order_by = &[$($order:expr),* $(,)?])?
        $(, limit = $limit:expr)?
        , returns = $($returns:tt)+
    ) => {
        $crate::db::__private::select_all(
            $exec,
            $cond,
            [$($($order),*)?],
            $crate::select_all!(@limit $($limit)?),
            $crate::__db_returns!($($returns)+),
        )
    };
    (
        $exec:expr,
        &[$($cond:expr),* $(,)?]
        $(, order_by = &[$($order:expr),* $(,)?])?
        $(, limit = $limit:expr)?
        $(,)?
    ) => {
        $crate::db::__private::select_all(
            $exec,
            [$($cond),*],
            [$($($order),*)?],
            $crate::select_all!(@limit $($limit)?),
            $crate::__db_returns!(),
        )
    };
    (
        $exec:expr,
        $cond:expr
        $(, order_by = &[$($order:expr),* $(,)?])?
        $(, limit = $limit:expr)?
        $(,)?
    ) => {
        $crate::db::__private::select_all(
            $exec,
            $cond,
            [$($($order),*)?],
            $crate::select_all!(@limit $($limit)?),
            $crate::__db_returns!(),
        )
    };
}

#[macro_export]
macro_rules! select_all_for_update {
    (@limit) => {
        ::core::option::Option::None
    };
    (@limit $limit:expr) => {
        ::core::option::Option::Some($limit)
    };
    (
        $tx:expr,
        &[$($cond:expr),* $(,)?]
        $(, order_by = &[$($order:expr),* $(,)?])?
        $(, limit = $limit:expr)?
        , returns = $($returns:tt)+
    ) => {
        $crate::db::__private::select_all_for_update(
            $tx,
            [$($cond),*],
            [$($($order),*)?],
            $crate::select_all_for_update!(@limit $($limit)?),
            $crate::__db_returns!($($returns)+),
        )
    };
    (
        $tx:expr,
        $cond:expr
        $(, order_by = &[$($order:expr),* $(,)?])?
        $(, limit = $limit:expr)?
        , returns = $($returns:tt)+
    ) => {
        $crate::db::__private::select_all_for_update(
            $tx,
            $cond,
            [$($($order),*)?],
            $crate::select_all_for_update!(@limit $($limit)?),
            $crate::__db_returns!($($returns)+),
        )
    };
    (
        $tx:expr,
        &[$($cond:expr),* $(,)?]
        $(, order_by = &[$($order:expr),* $(,)?])?
        $(, limit = $limit:expr)?
        $(,)?
    ) => {
        $crate::db::__private::select_all_for_update(
            $tx,
            [$($cond),*],
            [$($($order),*)?],
            $crate::select_all_for_update!(@limit $($limit)?),
            $crate::__db_returns!(),
        )
    };
    (
        $tx:expr,
        $cond:expr
        $(, order_by = &[$($order:expr),* $(,)?])?
        $(, limit = $limit:expr)?
        $(,)?
    ) => {
        $crate::db::__private::select_all_for_update(
            $tx,
            $cond,
            [$($($order),*)?],
            $crate::select_all_for_update!(@limit $($limit)?),
            $crate::__db_returns!(),
        )
    };
}

pub fn select_one<'e, 'a, E, M, C, R>(
    exec: E,
    conditions: C,
    returns: R,
) -> impl Future<Output = Result<Option<R::Output>, Exception>> + Send + 'e
where
    E: Executor<'e> + 'e,
    M: Model,
    C: IntoConditions<'a, M>,
    R: Returning<M>,
    R::Output: 'e,
{
    let query = build_select::<M>(&returns, conditions.into_conditions(), &[], Some(1), false)
        .build_query_as::<R::Output>();
    let (pg_exec, aborted) = exec.into_pg_executor();
    with_db_op("DB/select_one", Some(M::TABLE), aborted, async move {
        query?
            .fetch_optional(pg_exec)
            .await
            .map_err(|err| to_exception("select row failed", err))
    })
}

pub fn select_one_for_update<'e, 'a, M, C, R>(
    tx: &'e mut Tx<'_>,
    conditions: C,
    returns: R,
) -> impl Future<Output = Result<Option<R::Output>, Exception>> + Send + 'e
where
    M: Model,
    C: IntoConditions<'a, M>,
    R: Returning<M>,
    R::Output: 'e,
{
    let query = build_select::<M>(&returns, conditions.into_conditions(), &[], Some(1), true)
        .build_query_as::<R::Output>();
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

pub fn select_all<'e, 'a, E, M, C, R, const N: usize>(
    exec: E,
    conditions: C,
    orders: [Order<M>; N],
    limit: Option<i64>,
    returns: R,
) -> impl Future<Output = Result<Vec<R::Output>, Exception>> + Send + 'e
where
    E: Executor<'e> + 'e,
    M: Model,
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
    with_db_op("DB/select_all", Some(M::TABLE), aborted, async move {
        query?
            .fetch_all(pg_exec)
            .await
            .map_err(|err| to_exception("select rows failed", err))
    })
}

pub fn select_all_for_update<'e, 'a, M, C, R, const N: usize>(
    tx: &'e mut Tx<'_>,
    conditions: C,
    orders: [Order<M>; N],
    limit: Option<i64>,
    returns: R,
) -> impl Future<Output = Result<Vec<R::Output>, Exception>> + Send + 'e
where
    M: Model,
    C: IntoConditions<'a, M>,
    R: Returning<M>,
    R::Output: 'e,
{
    let query = build_select::<M>(&returns, conditions.into_conditions(), &orders, limit, true)
        .build_query_as::<R::Output>();
    let (pg_exec, aborted) = tx.into_pg_executor();
    with_db_op(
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

fn build_select<M: Model>(
    returns: &impl Returning<M>,
    filters: Vec<Condition<'_, M>>,
    orders: &[Order<M>],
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
