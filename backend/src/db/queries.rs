mod delete;
mod insert;
mod select;
mod update;

use std::time::Duration;
use std::time::Instant;

use super::builder::PgQueryBuilder;
use super::error::DB_INVALID_QUERY;
use super::error::DB_NOT_FOUND;
use super::returning::Returning;
use super::sql_expression::Condition;
use crate::app_error::AppError;
use crate::logging::request_scope::OperationKind;
use crate::logging::request_scope::record_request_operation;

pub use delete::delete;
pub use delete::delete_returning;
pub use insert::insert;
pub use insert::insert_batch;
pub use insert::insert_batch_returning;
pub use insert::insert_on_conflict_do_nothing;
pub use select::select_all;
pub use select::select_all_for_update;
pub use select::select_optional;
pub use select::select_optional_for_update;
pub use update::update;
pub use update::update_returning;

const SLOW_QUERY_THRESHOLD: Duration = Duration::from_millis(500);

pub(super) async fn track_db_query<T>(
    action: &'static str,
    table: Option<&'static str>,
    aborted: Option<&mut bool>,
    work: impl Future<Output = Result<T, AppError>>,
) -> Result<T, AppError> {
    let result = log_db_query(action, table, work).await;
    if let (Err(err), Some(aborted)) = (&result, aborted)
        && !matches!(err.code(), DB_NOT_FOUND | DB_INVALID_QUERY)
    {
        *aborted = true;
    }
    result
}

pub(super) async fn log_db_query<T>(
    action: &'static str,
    table: Option<&'static str>,
    work: impl Future<Output = Result<T, AppError>>,
) -> Result<T, AppError> {
    let started = Instant::now();
    let result = work.await;
    record_request_operation(
        OperationKind::PostgresPool,
        action,
        table,
        &result,
        started.elapsed(),
        SLOW_QUERY_THRESHOLD,
    );
    result
}

fn push_returning<M>(mut builder: PgQueryBuilder, returns: &impl Returning<M>) -> PgQueryBuilder {
    builder.push(" RETURNING ");
    returns.push_columns(&mut builder);
    builder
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
