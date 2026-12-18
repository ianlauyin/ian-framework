use sqlx::FromRow;
use sqlx::postgres::PgRow;

use super::builder::SeparatedBinds;

pub trait TableModel: Sized + Send + Unpin + for<'r> FromRow<'r, PgRow> {
    const TABLE: &'static str;
    const COLUMNS: &'static [&'static str];
    const INSERT_COLUMNS: &'static [&'static str];

    fn push_insert_values(&self, separated: &mut SeparatedBinds<'_>);
}
