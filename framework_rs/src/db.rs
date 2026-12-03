mod builder;
pub mod error;
pub mod executor;
pub mod expr;
mod macros;
pub mod migration;
pub mod model;
mod ops;
pub mod pool;
pub mod raw;
pub mod tx;

pub use ian_framework_rs_macros::Model;
pub use sqlx::postgres::{PgConnectOptions, PgPoolOptions, PgRow};
pub use sqlx::types::Json;
pub use sqlx::{FromRow, PgConnection, PgExecutor, PgPool};

pub use error::{
    DB_CHECK_VIOLATION, DB_CONNECT_FAILED, DB_FOREIGN_KEY_VIOLATION, DB_INVALID_QUERY,
    DB_MIGRATION_FAILED, DB_NOT_FOUND, DB_NOT_NULL_VIOLATION, DB_QUERY_FAILED, DB_UNIQUE_VIOLATION,
    DB_URL_INVALID, DbError,
};
pub use executor::Executor;
pub use expr::{
    Assignment, Column, ColumnArray, ColumnValue, Condition, IntoAssignments, IntoConditions,
};
pub use migration::Migration;
pub use model::Model;
pub use pool::{Db, parse_url};
pub use raw::RawQuery;
pub use tx::Tx;

pub use crate::{delete, insert, insert_batch, select_all, select_one, sql, update};

#[doc(hidden)]
pub mod __private {
    pub use sqlx::Row;

    pub type SqlxError = sqlx::Error;
    pub type PgQueryBuilder = super::builder::PgQueryBuilder;
    pub type Separated<'qb> = super::builder::Separated<'qb>;

    pub use super::ops::{delete, insert, insert_batch, select_all, select_one, update};
    pub use super::raw::raw;
}
