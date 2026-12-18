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
use crate::db::sql_expression::Assignment;
use crate::db::sql_expression::Condition;
use crate::db::sql_expression::IntoAssignments;
use crate::db::sql_expression::IntoConditions;
use crate::db::sql_expression::push_ident;

pub fn update<'e, 'a, E, M, C, A>(
    exec: E,
    conditions: C,
    assignments: A,
) -> impl Future<Output = Result<u64, AppError>> + Send + 'e
where
    E: PostgresExecutor<'e> + 'e,
    M: TableModel,
    C: IntoConditions<'a, M>,
    A: IntoAssignments<'a, M>,
{
    let query = build_update::<M>(conditions.into_conditions(), assignments.into_assignments())
        .and_then(PgQueryBuilder::build);
    let (pg_exec, aborted) = exec.into_pg_executor();
    track_db_query("DB/update", Some(M::TABLE), aborted, async move {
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
) -> impl Future<Output = Result<Vec<R::Output>, AppError>> + Send + 'e
where
    E: PostgresExecutor<'e> + 'e,
    M: TableModel,
    C: IntoConditions<'a, M>,
    A: IntoAssignments<'a, M>,
    R: Returning<M>,
    R::Output: 'e,
{
    let query = build_update::<M>(conditions.into_conditions(), assignments.into_assignments())
        .map(|builder| push_returning(builder, &returns))
        .and_then(PgQueryBuilder::build_query_as::<R::Output>);
    let (pg_exec, aborted) = exec.into_pg_executor();
    track_db_query("DB/update", Some(M::TABLE), aborted, async move {
        query?
            .fetch_all(pg_exec)
            .await
            .map_err(|err| to_exception("update rows failed", err))
    })
}

fn build_update<M: TableModel>(
    filters: Vec<Condition<'_, M>>,
    assignments: Vec<Assignment<'_, M>>,
) -> Result<PgQueryBuilder, AppError> {
    if filters.is_empty() {
        return Err(app_error!(
            code = DB_INVALID_QUERY,
            "update requires at least one condition"
        ));
    }
    if assignments.is_empty() {
        return Err(app_error!(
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
