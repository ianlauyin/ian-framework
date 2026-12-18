use super::push_returning;
use super::track_db_query;
use crate::app_error;
use crate::app_error::AppError;
use crate::db::builder::PgQueryBuilder;
use crate::db::error::DB_INVALID_QUERY;
use crate::db::error::to_exception;
use crate::db::executor::PostgresExecutor;
use crate::db::model::TableModel;
use crate::db::returning::Returning;
use crate::db::sql_expression::push_columns;
use crate::db::sql_expression::push_ident;

const MAX_POSTGRES_BIND_PARAMS: usize = u16::MAX as usize;

pub fn insert<'e, E, M, R>(
    exec: E,
    model: &M,
    returns: R,
) -> impl Future<Output = Result<R::Output, AppError>> + Send + 'e
where
    E: PostgresExecutor<'e> + 'e,
    M: TableModel,
    R: Returning<M>,
    R::Output: 'e,
{
    let query = build_insert(model, false, &returns).build_query_as::<R::Output>();
    let (pg_exec, aborted) = exec.into_pg_executor();
    track_db_query("DB/insert", Some(M::TABLE), aborted, async move {
        query?
            .fetch_one(pg_exec)
            .await
            .map_err(|err| to_exception("insert row failed", err))
    })
}

pub fn insert_on_conflict_do_nothing<'e, E, M, R>(
    exec: E,
    model: &M,
    returns: R,
) -> impl Future<Output = Result<Option<R::Output>, AppError>> + Send + 'e
where
    E: PostgresExecutor<'e> + 'e,
    M: TableModel,
    R: Returning<M>,
    R::Output: 'e,
{
    let query = build_insert(model, true, &returns).build_query_as::<R::Output>();
    let (pg_exec, aborted) = exec.into_pg_executor();
    track_db_query("DB/insert_or_ignore", Some(M::TABLE), aborted, async move {
        query?
            .fetch_optional(pg_exec)
            .await
            .map_err(|err| to_exception("insert row failed", err))
    })
}

pub fn insert_batch<'e, E, M>(
    exec: E,
    models: &[M],
) -> impl Future<Output = Result<u64, AppError>> + Send + 'e
where
    E: PostgresExecutor<'e> + 'e,
    M: TableModel,
{
    let query = if models.is_empty() {
        Ok(None)
    } else {
        build_insert_batch(models)
            .and_then(PgQueryBuilder::build)
            .map(Some)
    };
    let (pg_exec, aborted) = exec.into_pg_executor();
    track_db_query("DB/insert_batch", Some(M::TABLE), aborted, async move {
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
    returns: R,
) -> impl Future<Output = Result<Vec<R::Output>, AppError>> + Send + 'e
where
    E: PostgresExecutor<'e> + 'e,
    M: TableModel,
    R: Returning<M>,
    R::Output: 'e,
{
    let query = if models.is_empty() {
        Ok(None)
    } else {
        build_insert_batch(models)
            .map(|builder| push_returning(builder, &returns))
            .and_then(PgQueryBuilder::build_query_as::<R::Output>)
            .map(Some)
    };
    let (pg_exec, aborted) = exec.into_pg_executor();
    track_db_query("DB/insert_batch", Some(M::TABLE), aborted, async move {
        let Some(query) = query? else {
            return Ok(Vec::new());
        };
        query
            .fetch_all(pg_exec)
            .await
            .map_err(|err| to_exception("insert rows failed", err))
    })
}

fn build_insert<M: TableModel>(
    model: &M,
    ignore_conflict: bool,
    returns: &impl Returning<M>,
) -> PgQueryBuilder {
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
    push_returning(builder, returns)
}

fn build_insert_batch<M: TableModel>(models: &[M]) -> Result<PgQueryBuilder, AppError> {
    if M::INSERT_COLUMNS.is_empty() {
        return Err(app_error!(
            code = DB_INVALID_QUERY,
            "insert_batch requires at least one non-generated column"
        ));
    }
    if models.len() * M::INSERT_COLUMNS.len() > MAX_POSTGRES_BIND_PARAMS {
        return Err(app_error!(
            code = DB_INVALID_QUERY,
            "insert_batch exceeds the PostgreSQL bind limit"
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
