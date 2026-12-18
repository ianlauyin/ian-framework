mod builder;
mod error;
mod executor;
mod macros;
mod model;
mod pool;
mod queries;
mod raw;
mod returning;
mod sql_expression;
mod transaction;

pub use ian_framework_backend_derive::TableModel;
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
pub use executor::PostgresExecutor;
pub use model::TableModel;
pub use pool::PostgresPool;
pub use pool::parse_postgres_url;
pub use raw::RawQuery;
pub use sql_expression::Assignment;
pub use sql_expression::Column;
pub use sql_expression::Condition;
pub use sql_expression::OrderBy;
pub use transaction::PostgresTransaction;

pub use crate::delete;
pub use crate::insert;
pub use crate::insert_batch;
pub use crate::insert_on_conflict_do_nothing;
pub use crate::raw_sql;
pub use crate::select_all;
pub use crate::select_all_for_update;
pub use crate::select_optional;
pub use crate::select_optional_for_update;
pub use crate::update;

#[doc(hidden)]
pub mod __private {
    pub use sqlx::Row;

    pub type SqlxError = sqlx::Error;
    pub type PgQueryBuilder = super::builder::PgQueryBuilder;
    pub type SeparatedBinds<'qb> = super::builder::SeparatedBinds<'qb>;

    pub use super::queries::delete;
    pub use super::queries::delete_returning;
    pub use super::queries::insert;
    pub use super::queries::insert_batch;
    pub use super::queries::insert_batch_returning;
    pub use super::queries::insert_on_conflict_do_nothing;
    pub use super::queries::select_all;
    pub use super::queries::select_all_for_update;
    pub use super::queries::select_optional;
    pub use super::queries::select_optional_for_update;
    pub use super::queries::update;
    pub use super::queries::update_returning;
    pub use super::raw::raw;
    pub use super::returning::FullRow;
}
