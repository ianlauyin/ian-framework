use std::marker::PhantomData;

use chrono::DateTime;
use chrono::FixedOffset;
use chrono::Utc;
use serde::Serialize;
use sqlx::Encode;
use sqlx::Postgres;
use sqlx::Type;
use sqlx::postgres::PgHasArrayType;
use sqlx::types::Json;

use super::builder::PgQueryBuilder;

type WriteSqlFragment<'a> = Box<dyn FnOnce(&mut PgQueryBuilder) + Send + 'a>;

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

pub struct Column<M, V> {
    name: &'static str,
    marker: PhantomData<fn() -> (M, V)>,
}

impl<M, V> Column<M, V> {
    pub const fn new(name: &'static str) -> Self {
        Self {
            name,
            marker: PhantomData,
        }
    }

    pub const fn name(self) -> &'static str {
        self.name
    }

    pub fn eq<'a, U>(self, value: U) -> Condition<'a, M>
    where
        U: ColumnValue<'a, V> + Send + 'a,
    {
        self.binary_op(" = ", value)
    }

    pub fn ne<'a, U>(self, value: U) -> Condition<'a, M>
    where
        U: ColumnValue<'a, V> + Send + 'a,
    {
        self.binary_op(" <> ", value)
    }

    pub fn gt<'a, U>(self, value: U) -> Condition<'a, M>
    where
        U: ColumnValue<'a, V> + Send + 'a,
    {
        self.binary_op(" > ", value)
    }

    pub fn gte<'a, U>(self, value: U) -> Condition<'a, M>
    where
        U: ColumnValue<'a, V> + Send + 'a,
    {
        self.binary_op(" >= ", value)
    }

    pub fn lt<'a, U>(self, value: U) -> Condition<'a, M>
    where
        U: ColumnValue<'a, V> + Send + 'a,
    {
        self.binary_op(" < ", value)
    }

    pub fn lte<'a, U>(self, value: U) -> Condition<'a, M>
    where
        U: ColumnValue<'a, V> + Send + 'a,
    {
        self.binary_op(" <= ", value)
    }

    pub fn is_distinct_from<'a, U>(self, value: U) -> Condition<'a, M>
    where
        U: ColumnValue<'a, V> + Send + 'a,
    {
        self.binary_op(" IS DISTINCT FROM ", value)
    }

    pub fn is_null<'a>(self) -> Condition<'a, M> {
        let col = self.name;
        Condition::new(move |builder| {
            push_ident(builder, col);
            builder.push(" IS NULL");
        })
    }

    pub fn is_not_null<'a>(self) -> Condition<'a, M> {
        let col = self.name;
        Condition::new(move |builder| {
            push_ident(builder, col);
            builder.push(" IS NOT NULL");
        })
    }

    pub fn any<'a, U>(self, values: U) -> Condition<'a, M>
    where
        U: ColumnArray<'a, V> + Send + 'a,
    {
        let col = self.name;
        Condition::new(move |builder| {
            push_ident(builder, col);
            builder.push(" = ANY(");
            values.push_bind_array(builder);
            builder.push(")");
        })
    }

    pub fn not_any<'a, U>(self, values: U) -> Condition<'a, M>
    where
        U: ColumnArray<'a, V> + Send + 'a,
    {
        let col = self.name;
        Condition::new(move |builder| {
            builder.push("NOT (");
            push_ident(builder, col);
            builder.push(" = ANY(");
            values.push_bind_array(builder);
            builder.push("))");
        })
    }

    pub fn set<'a, U>(self, value: U) -> Assignment<'a, M>
    where
        U: ColumnValue<'a, V> + Send + 'a,
    {
        Assignment::bind(self.name, value)
    }

    pub const fn asc(self) -> OrderBy<M> {
        OrderBy::new(self.name, false)
    }

    pub const fn desc(self) -> OrderBy<M> {
        OrderBy::new(self.name, true)
    }

    fn binary_op<'a, U>(self, op: &'static str, value: U) -> Condition<'a, M>
    where
        U: ColumnValue<'a, V> + Send + 'a,
    {
        let col = self.name;
        Condition::new(move |builder| {
            push_ident(builder, col);
            builder.push(op);
            value.push_bind(builder);
        })
    }
}

pub trait TimestampColumn {}

impl TimestampColumn for DateTime<Utc> {}
impl TimestampColumn for Option<DateTime<Utc>> {}
impl TimestampColumn for DateTime<FixedOffset> {}
impl TimestampColumn for Option<DateTime<FixedOffset>> {}

pub trait NumericColumn {
    type Delta: Encode<'static, Postgres> + Type<Postgres> + Send + 'static;
}

macro_rules! impl_numeric_column {
    ($($ty:ty),+ $(,)?) => {
        $(
            impl NumericColumn for $ty {
                type Delta = $ty;
            }
            impl NumericColumn for Option<$ty> {
                type Delta = $ty;
            }
        )+
    };
}

impl_numeric_column!(i16, i32, i64, f32, f64);

impl<M, V: TimestampColumn> Column<M, V> {
    pub fn set_now(self) -> Assignment<'static, M> {
        Assignment::expr(self.name, "now()")
    }
}

impl<M, V: NumericColumn> Column<M, V> {
    pub fn increment_by(self, delta: V::Delta) -> Assignment<'static, M> {
        Assignment::increment_by(self.name, delta)
    }
}

impl<M> Column<M, String> {
    pub fn like(self, pattern: &str) -> Condition<'_, M> {
        let col = self.name;
        Condition::new(move |builder| {
            push_ident(builder, col);
            builder.push(" LIKE ");
            builder.push_bind(pattern);
        })
    }

    pub fn ilike(self, pattern: &str) -> Condition<'_, M> {
        let col = self.name;
        Condition::new(move |builder| {
            push_ident(builder, col);
            builder.push(" ILIKE ");
            builder.push_bind(pattern);
        })
    }
}

impl<M> Column<M, Option<String>> {
    pub fn like(self, pattern: &str) -> Condition<'_, M> {
        let col = self.name;
        Condition::new(move |builder| {
            push_ident(builder, col);
            builder.push(" LIKE ");
            builder.push_bind(pattern);
        })
    }

    pub fn ilike(self, pattern: &str) -> Condition<'_, M> {
        let col = self.name;
        Condition::new(move |builder| {
            push_ident(builder, col);
            builder.push(" ILIKE ");
            builder.push_bind(pattern);
        })
    }
}

impl<M, T> Column<M, Option<T>> {
    pub fn set_null<'a>(self) -> Assignment<'a, M> {
        Assignment::null(self.name)
    }
}

impl<M, V> Clone for Column<M, V> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<M, V> Copy for Column<M, V> {}

pub struct Condition<'a, M> {
    push: WriteSqlFragment<'a>,
    marker: PhantomData<fn() -> M>,
}

impl<'a, M> Condition<'a, M> {
    pub(crate) fn new(push: impl FnOnce(&mut PgQueryBuilder) + Send + 'a) -> Self {
        Self {
            push: Box::new(push),
            marker: PhantomData,
        }
    }

    pub fn and(self, other: Self) -> Self {
        let left = self.push;
        let right = other.push;
        Self::new(move |builder| {
            builder.push("(");
            left(builder);
            builder.push(" AND ");
            right(builder);
            builder.push(")");
        })
    }

    pub fn or(self, other: Self) -> Self {
        let left = self.push;
        let right = other.push;
        Self::new(move |builder| {
            builder.push("(");
            left(builder);
            builder.push(" OR ");
            right(builder);
            builder.push(")");
        })
    }

    pub fn negate(self) -> Self {
        let inner = self.push;
        Self::new(move |builder| {
            builder.push("NOT (");
            inner(builder);
            builder.push(")");
        })
    }

    pub(crate) fn push_into(self, builder: &mut PgQueryBuilder) {
        (self.push)(builder);
    }
}

pub struct OrderBy<M> {
    column: &'static str,
    desc: bool,
    marker: PhantomData<fn() -> M>,
}

impl<M> OrderBy<M> {
    const fn new(column: &'static str, desc: bool) -> Self {
        Self {
            column,
            desc,
            marker: PhantomData,
        }
    }

    pub(crate) fn push_into(&self, builder: &mut PgQueryBuilder) {
        push_ident(builder, self.column);
        if self.desc {
            builder.push(" DESC");
        }
    }
}

pub struct Assignment<'a, M> {
    column: &'static str,
    push_value: WriteSqlFragment<'a>,
    marker: PhantomData<fn() -> M>,
}

impl<'a, M> Assignment<'a, M> {
    fn bind<V, U>(column: &'static str, value: U) -> Self
    where
        U: ColumnValue<'a, V> + Send + 'a,
    {
        Self {
            column,
            push_value: Box::new(move |builder| {
                value.push_bind(builder);
            }),
            marker: PhantomData,
        }
    }

    fn null(column: &'static str) -> Self {
        Self::expr(column, "NULL")
    }

    fn expr(column: &'static str, sql: &'static str) -> Self {
        Self {
            column,
            push_value: Box::new(move |builder| {
                builder.push(sql);
            }),
            marker: PhantomData,
        }
    }

    fn increment_by<D>(column: &'static str, delta: D) -> Self
    where
        D: Encode<'static, Postgres> + Type<Postgres> + Send + 'static,
    {
        Self {
            column,
            push_value: Box::new(move |builder| {
                push_ident(builder, column);
                builder.push(" + ");
                builder.push_bind(delta);
            }),
            marker: PhantomData,
        }
    }

    pub(crate) fn push_set(self, builder: &mut PgQueryBuilder) {
        push_ident(builder, self.column);
        builder.push(" = ");
        (self.push_value)(builder);
    }
}

pub trait IntoConditions<'a, M> {
    fn into_conditions(self) -> Vec<Condition<'a, M>>;
}

impl<'a, M> IntoConditions<'a, M> for Condition<'a, M> {
    fn into_conditions(self) -> Vec<Condition<'a, M>> {
        vec![self]
    }
}

impl<'a, M, const N: usize> IntoConditions<'a, M> for [Condition<'a, M>; N] {
    fn into_conditions(self) -> Vec<Condition<'a, M>> {
        self.into_iter().collect()
    }
}

impl<'a, M> IntoConditions<'a, M> for Vec<Condition<'a, M>> {
    fn into_conditions(self) -> Vec<Condition<'a, M>> {
        self
    }
}

pub trait IntoAssignments<'a, M> {
    fn into_assignments(self) -> Vec<Assignment<'a, M>>;
}

impl<'a, M> IntoAssignments<'a, M> for Assignment<'a, M> {
    fn into_assignments(self) -> Vec<Assignment<'a, M>> {
        vec![self]
    }
}

impl<'a, M, const N: usize> IntoAssignments<'a, M> for [Assignment<'a, M>; N] {
    fn into_assignments(self) -> Vec<Assignment<'a, M>> {
        self.into_iter().collect()
    }
}

impl<'a, M> IntoAssignments<'a, M> for Vec<Assignment<'a, M>> {
    fn into_assignments(self) -> Vec<Assignment<'a, M>> {
        self
    }
}

pub(crate) fn push_ident(builder: &mut PgQueryBuilder, ident: &str) {
    builder.push("\"");
    builder.push(ident);
    builder.push("\"");
}

pub(crate) fn push_columns(builder: &mut PgQueryBuilder, columns: &[&str]) {
    for (index, col) in columns.iter().enumerate() {
        if index > 0 {
            builder.push(", ");
        }
        push_ident(builder, col);
    }
}
