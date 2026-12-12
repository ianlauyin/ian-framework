mod builder;
mod error;
mod executor;
mod expr;
mod macros;
mod model;
mod ops;
mod pool;
mod raw;
mod returning;
mod tx;

pub use ian_framework_rs_macros::Model;
pub use sqlx::FromRow;
pub use sqlx::PgPool;
pub use sqlx::postgres::PgConnectOptions;
pub use sqlx::postgres::PgPoolOptions;
pub use sqlx::postgres::PgRow;
pub use sqlx::types::Json;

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
pub use executor::Executor;
pub use expr::Assignment;
pub use expr::Column;
pub use expr::Condition;
pub use expr::Order;
pub use model::Model;
pub use pool::Db;
pub use pool::parse_url;
pub use raw::RawQuery;
pub use tx::Tx;

pub use crate::delete;
pub use crate::insert;
pub use crate::insert_batch;
pub use crate::insert_or_ignore;
pub use crate::select_all;
pub use crate::select_all_for_update;
pub use crate::select_one;
pub use crate::select_one_for_update;
pub use crate::sql;
pub use crate::update;

#[doc(hidden)]
pub mod __private {
    pub use sqlx::Row;

    pub type SqlxError = sqlx::Error;
    pub type PgQueryBuilder = super::builder::PgQueryBuilder;
    pub type Separated<'qb> = super::builder::Separated<'qb>;

    pub use super::ops::delete;
    pub use super::ops::delete_returning;
    pub use super::ops::insert;
    pub use super::ops::insert_batch;
    pub use super::ops::insert_batch_returning;
    pub use super::ops::insert_or_ignore;
    pub use super::ops::select_all;
    pub use super::ops::select_all_for_update;
    pub use super::ops::select_one;
    pub use super::ops::select_one_for_update;
    pub use super::ops::update;
    pub use super::ops::update_returning;
    pub use super::raw::raw;
    pub use super::returning::Whole;
}
