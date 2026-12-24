mod connection;
mod error;
mod expr;
mod model;
mod ops;
mod query;

pub use ian_framework_rs_macros::Model;
pub use sqlx::FromRow;
pub use sqlx::PgPool;
pub use sqlx::postgres::PgConnectOptions;
pub use sqlx::postgres::PgPoolOptions;
pub use sqlx::postgres::PgRow;
pub use sqlx::types::Json;

pub use crate::delete;
pub use crate::insert;
pub use crate::insert_batch;
pub use crate::select_all;
pub use crate::select_all_for_update;
pub use crate::select_one;
pub use crate::select_one_for_update;
pub use crate::sql;
pub use crate::update;

pub use connection::executor::Executor;
pub use connection::pool::Db;
pub use connection::pool::parse_url;
pub use connection::tx::Tx;
pub use error::DB_CHECK_VIOLATION;
pub use error::DB_CONNECT_FAILED;
pub use error::DB_FOREIGN_KEY_VIOLATION;
pub use error::DB_INVALID_QUERY;
pub use error::DB_MIGRATION_FAILED;
pub use error::DB_NOT_FOUND;
pub use error::DB_NOT_NULL_VIOLATION;
pub use error::DB_QUERY_FAILED;
pub use error::DB_UNIQUE_VIOLATION;
pub use error::DB_URL_INVALID;
pub use expr::assignment::Assignment;
pub use expr::column::Column;
pub use expr::condition::Condition;
pub use expr::order::Order;
pub use model::Model;
pub use query::raw::RawQuery;

#[doc(hidden)]
pub mod __private {
    pub use sqlx::Row;

    pub type SqlxError = sqlx::Error;
    pub type PgQueryBuilder = super::query::builder::PgQueryBuilder;
    pub type Separated<'qb> = super::query::builder::Separated<'qb>;

    pub use super::ops::Conflict;
    pub use super::ops::delete;
    pub use super::ops::delete_returning;
    pub use super::ops::insert;
    pub use super::ops::insert_batch;
    pub use super::ops::insert_batch_conflict_returning;
    pub use super::ops::insert_batch_returning;
    pub use super::ops::insert_conflict_returning;
    pub use super::ops::insert_ignore;
    pub use super::ops::select_all;
    pub use super::ops::select_all_for_update;
    pub use super::ops::select_one;
    pub use super::ops::select_one_for_update;
    pub use super::ops::update;
    pub use super::ops::update_returning;
    pub use super::query::raw::raw;
    pub use super::query::returning::Whole;
}
