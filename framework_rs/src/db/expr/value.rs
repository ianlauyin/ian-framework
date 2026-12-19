use serde::Serialize;
use sqlx::Encode;
use sqlx::Postgres;
use sqlx::Type;
use sqlx::postgres::PgHasArrayType;
use sqlx::types::Json;

use crate::db::query::builder::PgQueryBuilder;

pub trait ColumnValue<'a, V> {
    fn push_bind(self, builder: &mut PgQueryBuilder);
}

impl<'a, T> ColumnValue<'a, T> for T
where
    T: Encode<'a, Postgres> + Type<Postgres> + Send + 'a,
{
    fn push_bind(self, builder: &mut PgQueryBuilder) {
        builder.push_bind(self);
    }
}

impl<'a, T> ColumnValue<'a, Option<T>> for T
where
    T: Encode<'a, Postgres> + Type<Postgres> + Send + 'a,
{
    fn push_bind(self, builder: &mut PgQueryBuilder) {
        builder.push_bind(self);
    }
}

impl<'a> ColumnValue<'a, String> for &'a str {
    fn push_bind(self, builder: &mut PgQueryBuilder) {
        builder.push_bind(self);
    }
}

impl<'a> ColumnValue<'a, String> for &'a String {
    fn push_bind(self, builder: &mut PgQueryBuilder) {
        builder.push_bind(self.as_str());
    }
}

impl<'a> ColumnValue<'a, Option<String>> for &'a str {
    fn push_bind(self, builder: &mut PgQueryBuilder) {
        builder.push_bind(self);
    }
}

impl<'a> ColumnValue<'a, Option<String>> for &'a String {
    fn push_bind(self, builder: &mut PgQueryBuilder) {
        builder.push_bind(self.as_str());
    }
}

impl<'a> ColumnValue<'a, Option<String>> for Option<&'a str> {
    fn push_bind(self, builder: &mut PgQueryBuilder) {
        builder.push_bind(self);
    }
}

impl<'a> ColumnValue<'a, Option<String>> for Option<&'a String> {
    fn push_bind(self, builder: &mut PgQueryBuilder) {
        builder.push_bind(self.map(String::as_str));
    }
}

impl<'a, T> ColumnValue<'a, Json<T>> for Json<&'a T>
where
    T: Serialize + Send + Sync + 'a,
{
    fn push_bind(self, builder: &mut PgQueryBuilder) {
        builder.push_bind(self);
    }
}

impl<'a, T> ColumnValue<'a, Option<Json<T>>> for Json<&'a T>
where
    T: Serialize + Send + Sync + 'a,
{
    fn push_bind(self, builder: &mut PgQueryBuilder) {
        builder.push_bind(self);
    }
}

pub trait ColumnArray<'a, V> {
    fn push_bind_array(self, builder: &mut PgQueryBuilder);
}

impl<'a, T> ColumnArray<'a, T> for &'a [T]
where
    T: Encode<'a, Postgres> + Type<Postgres> + PgHasArrayType + Sync + 'a,
{
    fn push_bind_array(self, builder: &mut PgQueryBuilder) {
        builder.push_bind(self);
    }
}

impl<'a, T> ColumnArray<'a, T> for Vec<T>
where
    T: Encode<'a, Postgres> + Type<Postgres> + PgHasArrayType + Send + 'a,
{
    fn push_bind_array(self, builder: &mut PgQueryBuilder) {
        builder.push_bind(self);
    }
}

impl<'a, T> ColumnArray<'a, Option<T>> for &'a [T]
where
    T: Encode<'a, Postgres> + Type<Postgres> + PgHasArrayType + Sync + 'a,
{
    fn push_bind_array(self, builder: &mut PgQueryBuilder) {
        builder.push_bind(self);
    }
}

impl<'a, T> ColumnArray<'a, Option<T>> for Vec<T>
where
    T: Encode<'a, Postgres> + Type<Postgres> + PgHasArrayType + Send + 'a,
{
    fn push_bind_array(self, builder: &mut PgQueryBuilder) {
        builder.push_bind(self);
    }
}

impl<'a> ColumnArray<'a, String> for &'a [&'a str] {
    fn push_bind_array(self, builder: &mut PgQueryBuilder) {
        builder.push_bind(self);
    }
}

impl<'a> ColumnArray<'a, Option<String>> for &'a [&'a str] {
    fn push_bind_array(self, builder: &mut PgQueryBuilder) {
        builder.push_bind(self);
    }
}
