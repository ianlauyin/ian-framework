use std::marker::PhantomData;

use sqlx::Encode;
use sqlx::Postgres;
use sqlx::Type;

use crate::db::expr::value::ColumnValue;
use crate::db::query::builder::PgQueryBuilder;
use crate::db::query::builder::push_ident;

use super::PushFn;

pub struct Assignment<'a, M> {
    column: &'static str,
    push_value: PushFn<'a>,
    marker: PhantomData<fn() -> M>,
}

impl<'a, M> Assignment<'a, M> {
    pub(super) fn bind<V, U>(column: &'static str, value: U) -> Self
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

    pub(super) fn null(column: &'static str) -> Self {
        Self::expr(column, "NULL")
    }

    pub(super) fn expr(column: &'static str, sql: &'static str) -> Self {
        Self {
            column,
            push_value: Box::new(move |builder| {
                builder.push(sql);
            }),
            marker: PhantomData,
        }
    }

    pub(super) fn add<D>(column: &'static str, delta: D) -> Self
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
