use sqlx::FromRow;
use sqlx::postgres::PgRow;

use crate::db::query::builder::Separated;

pub trait Model: Sized + Send + Unpin + for<'r> FromRow<'r, PgRow> {
    const TABLE: &'static str;
    const COLUMNS: &'static [&'static str];
    const INSERT_COLUMNS: &'static [&'static str];
    const PK_COLUMNS: &'static [&'static str];

    fn push_insert_values(&self, separated: &mut Separated<'_>);
}
