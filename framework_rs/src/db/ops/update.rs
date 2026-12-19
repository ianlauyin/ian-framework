use super::push_returning;
use super::push_where;
use super::with_db_op;
use crate::db::connection::executor::Executor;
use crate::db::error::DB_INVALID_QUERY;
use crate::db::error::to_exception;
use crate::db::expr::assignment::Assignment;
use crate::db::expr::assignment::IntoAssignments;
use crate::db::expr::condition::Condition;
use crate::db::expr::condition::IntoConditions;
use crate::db::model::Model;
use crate::db::query::builder::PgQueryBuilder;
use crate::db::query::builder::push_ident;
use crate::db::query::returning::Returning;
use crate::exception;
use crate::exception::Exception;

#[macro_export]
macro_rules! update {
    ($exec:expr, &[$($cond:expr),* $(,)?], &[$($assign:expr),* $(,)?], returns = $($returns:tt)+) => {
        $crate::db::__private::update_returning(
            $exec,
            [$($cond),*],
            [$($assign),*],
            $crate::__db_returns!($($returns)+),
        )
    };
    ($exec:expr, &[$($cond:expr),* $(,)?], $assign:expr, returns = $($returns:tt)+) => {
        $crate::db::__private::update_returning(
            $exec,
            [$($cond),*],
            $assign,
            $crate::__db_returns!($($returns)+),
        )
    };
    ($exec:expr, $cond:expr, &[$($assign:expr),* $(,)?], returns = $($returns:tt)+) => {
        $crate::db::__private::update_returning(
            $exec,
            $cond,
            [$($assign),*],
            $crate::__db_returns!($($returns)+),
        )
    };
    ($exec:expr, $cond:expr, $assign:expr, returns = $($returns:tt)+) => {
        $crate::db::__private::update_returning(
            $exec,
            $cond,
            $assign,
            $crate::__db_returns!($($returns)+),
        )
    };
    ($exec:expr, &[$($cond:expr),* $(,)?], &[$($assign:expr),* $(,)?] $(,)?) => {
        $crate::db::__private::update($exec, [$($cond),*], [$($assign),*])
    };
    ($exec:expr, &[$($cond:expr),* $(,)?], $assign:expr $(,)?) => {
        $crate::db::__private::update($exec, [$($cond),*], $assign)
    };
    ($exec:expr, $cond:expr, &[$($assign:expr),* $(,)?] $(,)?) => {
        $crate::db::__private::update($exec, $cond, [$($assign),*])
    };
    ($exec:expr, $cond:expr, $assign:expr $(,)?) => {
        $crate::db::__private::update($exec, $cond, $assign)
    };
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

pub fn update_returning<'e, 'a, E, M, C, A, R>(
    exec: E,
    conditions: C,
    assignments: A,
    returns: R,
) -> impl Future<Output = Result<Vec<R::Output>, Exception>> + Send + 'e
where
    E: Executor<'e> + 'e,
    M: Model,
    C: IntoConditions<'a, M>,
    A: IntoAssignments<'a, M>,
    R: Returning<M>,
    R::Output: 'e,
{
    let query = build_update::<M>(conditions.into_conditions(), assignments.into_assignments())
        .map(|builder| push_returning(builder, &returns))
        .and_then(PgQueryBuilder::build_query_as::<R::Output>);
    let (pg_exec, aborted) = exec.into_pg_executor();
    with_db_op("DB/update", Some(M::TABLE), aborted, async move {
        query?
            .fetch_all(pg_exec)
            .await
            .map_err(|err| to_exception("update rows failed", err))
    })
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
