pub mod delete;
pub mod error;
pub mod executor;
pub mod expr;
pub mod insert;
pub mod migration;
pub mod model;
pub mod pool;
pub mod raw;
pub mod select;
pub mod tx;
pub mod update;

pub use ian_framework_rs_macros::Model;
pub use sqlx::postgres::{PgConnectOptions, PgPoolOptions, PgRow};
pub use sqlx::types::Json;
pub use sqlx::{FromRow, PgConnection, PgExecutor, PgPool};

pub use self::delete::DeleteQuery;
pub use self::error::{
    DB_CHECK_VIOLATION, DB_CONNECT_FAILED, DB_FOREIGN_KEY_VIOLATION, DB_INVALID_QUERY,
    DB_MIGRATION_FAILED, DB_NOT_FOUND, DB_NOT_NULL_VIOLATION, DB_QUERY_FAILED, DB_UNIQUE_VIOLATION,
    DB_URL_INVALID,
};
pub use self::executor::Executor;
pub use self::expr::{
    Assignment, Column, ColumnArray, ColumnValue, Condition, NullsOrder, Order, OrderDir,
};
pub use self::insert::{InsertQuery, ModelInsert, ValuesInsert};
pub use self::migration::Migration;
pub use self::model::Model;
pub use self::pool::{Db, parse_url};
pub use self::raw::{RawQuery, raw};
pub use self::select::SelectQuery;
pub use self::tx::Tx;
pub use self::update::UpdateQuery;

#[doc(hidden)]
pub mod __private {
    use sqlx::query_builder::Separated as SqlxSeparated;
    use sqlx::{Postgres, QueryBuilder};

    pub type SqlxError = sqlx::Error;
    pub type PgQueryBuilder = QueryBuilder<Postgres>;
    pub type Separated<'qb> = SqlxSeparated<'qb, Postgres, &'static str>;

    pub use sqlx::Row;
}
