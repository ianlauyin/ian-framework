mod builder;
mod error;
mod executor;
mod expr;
mod macros;
mod migration;
mod model;
mod ops;
mod pool;
mod raw;
mod returning;
mod tx;

pub use ian_framework_rs_macros::Model;
pub use sqlx::postgres::{PgConnectOptions, PgPoolOptions, PgRow};
pub use sqlx::types::Json;
pub use sqlx::{FromRow, PgPool};

pub use error::{
    DB_CHECK_VIOLATION, DB_CONNECT_FAILED, DB_FOREIGN_KEY_VIOLATION, DB_INVALID_QUERY,
    DB_MIGRATION_FAILED, DB_NOT_FOUND, DB_NOT_NULL_VIOLATION, DB_QUERY_FAILED, DB_UNIQUE_VIOLATION,
    DB_URL_INVALID,
};
pub use executor::Executor;
pub use expr::{Assignment, Column, Condition, Order};
pub use migration::Migration;
pub use model::Model;
pub use pool::{Db, parse_url};
pub use raw::RawQuery;
pub use tx::Tx;

pub use crate::{
    delete, insert, insert_batch, insert_or_ignore, select_all, select_all_for_update, select_one,
    select_one_for_update, sql, update,
};

#[doc(hidden)]
pub mod __private {
    pub use sqlx::Row;

    pub type SqlxError = sqlx::Error;
    pub type PgQueryBuilder = super::builder::PgQueryBuilder;
    pub type Separated<'qb> = super::builder::Separated<'qb>;

    pub use super::ops::{
        delete, delete_returning, insert, insert_batch, insert_batch_returning, insert_or_ignore,
        select_all, select_all_for_update, select_one, select_one_for_update, update,
        update_returning,
    };
    pub use super::raw::raw;
    pub use super::returning::Whole;
}
