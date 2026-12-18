use super::push_returning;
use super::push_where;
use super::track_db_query;
use crate::app_error;
use crate::app_error::AppError;
use crate::db::builder::PgQueryBuilder;
use crate::db::error::DB_INVALID_QUERY;
use crate::db::error::to_exception;
use crate::db::executor::PostgresExecutor;
use crate::db::model::TableModel;
use crate::db::returning::Returning;
use crate::db::sql_expression::Condition;
use crate::db::sql_expression::IntoConditions;
use crate::db::sql_expression::push_ident;

pub fn delete<'e, 'a, E, M, C>(
    exec: E,
    conditions: C,
) -> impl Future<Output = Result<u64, AppError>> + Send + 'e
where
    E: PostgresExecutor<'e> + 'e,
    M: TableModel,
    C: IntoConditions<'a, M>,
{
    let query = build_delete::<M>(conditions.into_conditions()).and_then(PgQueryBuilder::build);
    let (pg_exec, aborted) = exec.into_pg_executor();
    track_db_query("DB/delete", Some(M::TABLE), aborted, async move {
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
) -> impl Future<Output = Result<Vec<R::Output>, AppError>> + Send + 'e
where
    E: PostgresExecutor<'e> + 'e,
    M: TableModel,
    C: IntoConditions<'a, M>,
    R: Returning<M>,
    R::Output: 'e,
{
    let query = build_delete::<M>(conditions.into_conditions())
        .map(|builder| push_returning(builder, &returns))
        .and_then(PgQueryBuilder::build_query_as::<R::Output>);
    let (pg_exec, aborted) = exec.into_pg_executor();
    track_db_query("DB/delete", Some(M::TABLE), aborted, async move {
        query?
            .fetch_all(pg_exec)
            .await
            .map_err(|err| to_exception("delete rows failed", err))
    })
}

fn build_delete<M: TableModel>(filters: Vec<Condition<'_, M>>) -> Result<PgQueryBuilder, AppError> {
    if filters.is_empty() {
        return Err(app_error!(
            code = DB_INVALID_QUERY,
            "delete requires at least one condition"
        ));
    }
    let mut builder = PgQueryBuilder::new("DELETE FROM ");
    push_ident(&mut builder, M::TABLE);
    push_where(&mut builder, filters);
    Ok(builder)
}
