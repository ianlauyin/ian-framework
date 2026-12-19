use super::push_returning;
use super::push_where;
use super::with_db_op;
use crate::db::connection::executor::Executor;
use crate::db::error::DB_INVALID_QUERY;
use crate::db::error::to_exception;
use crate::db::expr::condition::Condition;
use crate::db::expr::condition::IntoConditions;
use crate::db::model::Model;
use crate::db::query::builder::PgQueryBuilder;
use crate::db::query::builder::push_ident;
use crate::db::query::returning::Returning;
use crate::exception;
use crate::exception::Exception;

#[macro_export]
macro_rules! delete {
    ($exec:expr, &[$($cond:expr),* $(,)?], returns = $($returns:tt)+) => {
        $crate::db::__private::delete_returning(
            $exec,
            [$($cond),*],
            $crate::__db_returns!($($returns)+),
        )
    };
    ($exec:expr, $cond:expr, returns = $($returns:tt)+) => {
        $crate::db::__private::delete_returning($exec, $cond, $crate::__db_returns!($($returns)+))
    };
    ($exec:expr, &[$($cond:expr),* $(,)?] $(,)?) => {
        $crate::db::__private::delete($exec, [$($cond),*])
    };
    ($exec:expr, $cond:expr $(,)?) => {
        $crate::db::__private::delete($exec, $cond)
    };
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

pub fn delete_returning<'e, 'a, E, M, C, R>(
    exec: E,
    conditions: C,
    returns: R,
) -> impl Future<Output = Result<Vec<R::Output>, Exception>> + Send + 'e
where
    E: Executor<'e> + 'e,
    M: Model,
    C: IntoConditions<'a, M>,
    R: Returning<M>,
    R::Output: 'e,
{
    let query = build_delete::<M>(conditions.into_conditions())
        .map(|builder| push_returning(builder, &returns))
        .and_then(PgQueryBuilder::build_query_as::<R::Output>);
    let (pg_exec, aborted) = exec.into_pg_executor();
    with_db_op("DB/delete", Some(M::TABLE), aborted, async move {
        query?
            .fetch_all(pg_exec)
            .await
            .map_err(|err| to_exception("delete rows failed", err))
    })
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
