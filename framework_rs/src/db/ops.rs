#![allow(clippy::needless_pass_by_value, reason = "The operation macros pass temporary values, and the future does not borrow them.")]

mod delete;
mod insert;
mod select;
mod update;

use std::time::Duration;
use std::time::Instant;

use crate::db::error::DB_INVALID_QUERY;
use crate::db::error::DB_NOT_FOUND;
use crate::db::expr::condition::Condition;
use crate::db::query::builder::PgQueryBuilder;
use crate::db::query::returning::Returning;
use crate::exception::Exception;
use crate::logging::request_scope::OpKind;
use crate::logging::request_scope::record_op;

pub use delete::delete;
pub use delete::delete_returning;
pub use insert::Conflict;
pub use insert::insert;
pub use insert::insert_batch;
pub use insert::insert_batch_conflict_returning;
pub use insert::insert_batch_returning;
pub use insert::insert_conflict_returning;
pub use insert::insert_ignore;
pub use select::select_all;
pub use select::select_all_for_update;
pub use select::select_one;
pub use select::select_one_for_update;
pub use update::update;
pub use update::update_returning;

const DB_SLOW: Duration = Duration::from_millis(500);

pub(super) async fn with_db_op<T>(action: &'static str, table: Option<&'static str>, aborted: Option<&mut bool>, work: impl Future<Output = Result<T, Exception>>) -> Result<T, Exception> {
    let result = with_db_log(action, table, work).await;
    if let (Err(err), Some(aborted)) = (&result, aborted)
        && !matches!(err.code(), DB_NOT_FOUND | DB_INVALID_QUERY)
    {
        *aborted = true;
    }
    result
}

pub(super) async fn with_db_log<T>(action: &'static str, table: Option<&'static str>, work: impl Future<Output = Result<T, Exception>>) -> Result<T, Exception> {
    let started = Instant::now();
    let result = work.await;
    record_op(OpKind::Db, action, table, &result, started.elapsed(), DB_SLOW);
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
