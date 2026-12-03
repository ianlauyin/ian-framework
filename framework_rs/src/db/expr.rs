use std::marker::PhantomData;

use serde::Serialize;
use sqlx::postgres::PgHasArrayType;
use sqlx::types::Json;
use sqlx::{Encode, Postgres, QueryBuilder, Type};

type PushFn<'a> = Box<dyn FnOnce(&mut QueryBuilder<Postgres>) + Send + 'a>;

pub trait ColumnValue<'a, V> {
    fn push_bind(self, builder: &mut QueryBuilder<Postgres>);
}

impl<'a, T> ColumnValue<'a, T> for T
where
    T: Encode<'a, Postgres> + Type<Postgres> + Send + 'a,
{
    fn push_bind(self, builder: &mut QueryBuilder<Postgres>) {
        builder.push_bind(self);
    }
}

impl<'a, T> ColumnValue<'a, Option<T>> for T
where
    T: Encode<'a, Postgres> + Type<Postgres> + Send + 'a,
{
    fn push_bind(self, builder: &mut QueryBuilder<Postgres>) {
        builder.push_bind(self);
    }
}

impl<'a> ColumnValue<'a, String> for &'a str {
    fn push_bind(self, builder: &mut QueryBuilder<Postgres>) {
        builder.push_bind(self);
    }
}

impl<'a> ColumnValue<'a, String> for &'a String {
    fn push_bind(self, builder: &mut QueryBuilder<Postgres>) {
        builder.push_bind(self.as_str());
    }
}

impl<'a> ColumnValue<'a, Option<String>> for &'a str {
    fn push_bind(self, builder: &mut QueryBuilder<Postgres>) {
        builder.push_bind(self);
    }
}

impl<'a> ColumnValue<'a, Option<String>> for &'a String {
    fn push_bind(self, builder: &mut QueryBuilder<Postgres>) {
        builder.push_bind(self.as_str());
    }
}

impl<'a> ColumnValue<'a, Option<String>> for Option<&'a str> {
    fn push_bind(self, builder: &mut QueryBuilder<Postgres>) {
        builder.push_bind(self);
    }
}

impl<'a> ColumnValue<'a, Option<String>> for Option<&'a String> {
    fn push_bind(self, builder: &mut QueryBuilder<Postgres>) {
        builder.push_bind(self.map(String::as_str));
    }
}

impl<'a, T> ColumnValue<'a, Json<T>> for Json<&'a T>
where
    T: Serialize + Send + Sync + 'a,
{
    fn push_bind(self, builder: &mut QueryBuilder<Postgres>) {
        builder.push_bind(self);
    }
}

impl<'a, T> ColumnValue<'a, Option<Json<T>>> for Json<&'a T>
where
    T: Serialize + Send + Sync + 'a,
{
    fn push_bind(self, builder: &mut QueryBuilder<Postgres>) {
        builder.push_bind(self);
    }
}

pub trait ColumnArray<'a, V> {
    fn push_bind_array(self, builder: &mut QueryBuilder<Postgres>);
}

impl<'a, T> ColumnArray<'a, T> for &'a [T]
where
    T: Encode<'a, Postgres> + Type<Postgres> + PgHasArrayType + Sync + 'a,
{
    fn push_bind_array(self, builder: &mut QueryBuilder<Postgres>) {
        builder.push_bind(self);
    }
}

impl<'a, T> ColumnArray<'a, T> for Vec<T>
where
    T: Encode<'a, Postgres> + Type<Postgres> + PgHasArrayType + Send + 'a,
{
    fn push_bind_array(self, builder: &mut QueryBuilder<Postgres>) {
        builder.push_bind(self);
    }
}

impl<'a, T> ColumnArray<'a, Option<T>> for &'a [T]
where
    T: Encode<'a, Postgres> + Type<Postgres> + PgHasArrayType + Sync + 'a,
{
    fn push_bind_array(self, builder: &mut QueryBuilder<Postgres>) {
        builder.push_bind(self);
    }
}

impl<'a, T> ColumnArray<'a, Option<T>> for Vec<T>
where
    T: Encode<'a, Postgres> + Type<Postgres> + PgHasArrayType + Send + 'a,
{
    fn push_bind_array(self, builder: &mut QueryBuilder<Postgres>) {
        builder.push_bind(self);
    }
}

impl<'a> ColumnArray<'a, String> for &'a [&'a str] {
    fn push_bind_array(self, builder: &mut QueryBuilder<Postgres>) {
        builder.push_bind(self);
    }
}

impl<'a> ColumnArray<'a, Option<String>> for &'a [&'a str] {
    fn push_bind_array(self, builder: &mut QueryBuilder<Postgres>) {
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

    pub fn eq<'a, T>(self, value: T) -> Condition<'a>
    where
        T: ColumnValue<'a, V> + Send + 'a,
    {
        self.binary(" = ", value)
    }

    pub fn ne<'a, T>(self, value: T) -> Condition<'a>
    where
        T: ColumnValue<'a, V> + Send + 'a,
    {
        self.binary(" <> ", value)
    }

    pub fn gt<'a, T>(self, value: T) -> Condition<'a>
    where
        T: ColumnValue<'a, V> + Send + 'a,
    {
        self.binary(" > ", value)
    }

    pub fn gte<'a, T>(self, value: T) -> Condition<'a>
    where
        T: ColumnValue<'a, V> + Send + 'a,
    {
        self.binary(" >= ", value)
    }

    pub fn lt<'a, T>(self, value: T) -> Condition<'a>
    where
        T: ColumnValue<'a, V> + Send + 'a,
    {
        self.binary(" < ", value)
    }

    pub fn lte<'a, T>(self, value: T) -> Condition<'a>
    where
        T: ColumnValue<'a, V> + Send + 'a,
    {
        self.binary(" <= ", value)
    }

    pub fn is_distinct_from<'a, T>(self, value: T) -> Condition<'a>
    where
        T: ColumnValue<'a, V> + Send + 'a,
    {
        self.binary(" IS DISTINCT FROM ", value)
    }

    pub fn any<'a, T>(self, values: T) -> Condition<'a>
    where
        T: ColumnArray<'a, V> + Send + 'a,
    {
        let col = self.name;
        Condition::new(move |builder| {
            push_ident(builder, col);
            builder.push(" = ANY(");
            values.push_bind_array(builder);
            builder.push(")");
        })
    }

    pub fn not_any<'a, T>(self, values: T) -> Condition<'a>
    where
        T: ColumnArray<'a, V> + Send + 'a,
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

    pub fn is_null<'a>(self) -> Condition<'a> {
        let col = self.name;
        Condition::new(move |builder| {
            push_ident(builder, col);
            builder.push(" IS NULL");
        })
    }

    pub fn is_not_null<'a>(self) -> Condition<'a> {
        let col = self.name;
        Condition::new(move |builder| {
            push_ident(builder, col);
            builder.push(" IS NOT NULL");
        })
    }

    pub fn like(self, pattern: &str) -> Condition<'_> {
        let col = self.name;
        Condition::new(move |builder| {
            push_ident(builder, col);
            builder.push(" LIKE ");
            builder.push_bind(pattern);
        })
    }

    pub fn ilike(self, pattern: &str) -> Condition<'_> {
        let col = self.name;
        Condition::new(move |builder| {
            push_ident(builder, col);
            builder.push(" ILIKE ");
            builder.push_bind(pattern);
        })
    }

    pub const fn asc(self) -> Order {
        Order {
            column: self.name,
            dir: OrderDir::Asc,
            nulls: None,
        }
    }

    pub const fn desc(self) -> Order {
        Order {
            column: self.name,
            dir: OrderDir::Desc,
            nulls: None,
        }
    }

    pub fn set<'a, T>(self, value: T) -> Assignment<'a>
    where
        T: ColumnValue<'a, V> + Send + 'a,
    {
        Assignment {
            column: self.name,
            push_value: Box::new(move |builder| {
                value.push_bind(builder);
            }),
        }
    }

    pub fn set_null<'a>(self) -> Assignment<'a> {
        Assignment {
            column: self.name,
            push_value: Box::new(|builder| {
                builder.push("NULL");
            }),
        }
    }

    pub fn set_raw<'a>(self, sql: &'static str) -> Assignment<'a> {
        Assignment {
            column: self.name,
            push_value: Box::new(move |builder| {
                builder.push(sql);
            }),
        }
    }

    fn binary<'a, T>(self, op: &'static str, value: T) -> Condition<'a>
    where
        T: ColumnValue<'a, V> + Send + 'a,
    {
        let col = self.name;
        Condition::new(move |builder| {
            push_ident(builder, col);
            builder.push(op);
            value.push_bind(builder);
        })
    }
}

impl<M, V> Clone for Column<M, V> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<M, V> Copy for Column<M, V> {}

pub struct Condition<'a> {
    push: PushFn<'a>,
}

impl<'a> Condition<'a> {
    pub(crate) fn new(push: impl FnOnce(&mut QueryBuilder<Postgres>) + Send + 'a) -> Self {
        Self {
            push: Box::new(push),
        }
    }

    pub fn raw(sql: &'a str) -> Self {
        Self::new(move |builder| {
            builder.push("(");
            builder.push(sql);
            builder.push(")");
        })
    }

    pub fn and(self, other: Self) -> Self {
        Self::new(move |builder| {
            builder.push("(");
            self.push_into(builder);
            builder.push(" AND ");
            other.push_into(builder);
            builder.push(")");
        })
    }

    pub fn or(self, other: Self) -> Self {
        Self::new(move |builder| {
            builder.push("(");
            self.push_into(builder);
            builder.push(" OR ");
            other.push_into(builder);
            builder.push(")");
        })
    }

    pub fn all(conditions: Vec<Self>) -> Self {
        Self::join(conditions, " AND ", "TRUE")
    }

    pub fn any_of(conditions: Vec<Self>) -> Self {
        Self::join(conditions, " OR ", "FALSE")
    }

    pub fn negate(self) -> Self {
        Self::new(move |builder| {
            builder.push("NOT (");
            self.push_into(builder);
            builder.push(")");
        })
    }

    pub(crate) fn push_into(self, builder: &mut QueryBuilder<Postgres>) {
        (self.push)(builder);
    }

    fn join(conditions: Vec<Self>, sep: &'static str, empty: &'static str) -> Self {
        Self::new(move |builder| {
            if conditions.is_empty() {
                builder.push(empty);
                return;
            }
            builder.push("(");
            for (index, condition) in conditions.into_iter().enumerate() {
                if index > 0 {
                    builder.push(sep);
                }
                condition.push_into(builder);
            }
            builder.push(")");
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderDir {
    Asc,
    Desc,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NullsOrder {
    First,
    Last,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Order {
    column: &'static str,
    dir: OrderDir,
    nulls: Option<NullsOrder>,
}

impl Order {
    pub const fn nulls_first(mut self) -> Self {
        self.nulls = Some(NullsOrder::First);
        self
    }

    pub const fn nulls_last(mut self) -> Self {
        self.nulls = Some(NullsOrder::Last);
        self
    }

    pub(crate) fn push_into(self, builder: &mut QueryBuilder<Postgres>) {
        push_ident(builder, self.column);
        match self.dir {
            OrderDir::Asc => builder.push(" ASC"),
            OrderDir::Desc => builder.push(" DESC"),
        };
        match self.nulls {
            Some(NullsOrder::First) => {
                builder.push(" NULLS FIRST");
            }
            Some(NullsOrder::Last) => {
                builder.push(" NULLS LAST");
            }
            None => {}
        }
    }
}

pub struct Assignment<'a> {
    column: &'static str,
    push_value: PushFn<'a>,
}

impl Assignment<'_> {
    pub(crate) const fn column(&self) -> &'static str {
        self.column
    }

    pub(crate) fn push_set(self, builder: &mut QueryBuilder<Postgres>) {
        push_ident(builder, self.column);
        builder.push(" = ");
        (self.push_value)(builder);
    }

    pub(crate) fn push_value(self, builder: &mut QueryBuilder<Postgres>) {
        (self.push_value)(builder);
    }
}

pub(crate) fn push_ident(builder: &mut QueryBuilder<Postgres>, ident: &str) {
    builder.push("\"");
    builder.push(ident);
    builder.push("\"");
}

pub(crate) fn push_columns(builder: &mut QueryBuilder<Postgres>, columns: &[&str]) {
    for (index, column) in columns.iter().enumerate() {
        if index > 0 {
            builder.push(", ");
        }
        push_ident(builder, column);
    }
}
