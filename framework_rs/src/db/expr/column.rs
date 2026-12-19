use std::marker::PhantomData;

use chrono::DateTime;
use chrono::FixedOffset;
use chrono::Utc;
use sqlx::Encode;
use sqlx::Postgres;
use sqlx::Type;

use crate::db::expr::assignment::Assignment;
use crate::db::expr::condition::Condition;
use crate::db::expr::order::Order;
use crate::db::expr::value::ColumnArray;
use crate::db::expr::value::ColumnValue;
use crate::db::query::builder::push_ident;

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

    pub const fn asc(self) -> Order<M> {
        Order::new(self.name, false)
    }

    pub const fn desc(self) -> Order<M> {
        Order::new(self.name, true)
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
    #[expect(clippy::should_implement_trait)]
    pub fn add(self, delta: V::Delta) -> Assignment<'static, M> {
        Assignment::add(self.name, delta)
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
