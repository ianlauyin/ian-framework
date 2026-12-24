use std::marker::PhantomData;

use crate::db::query::builder::PgQueryBuilder;

use super::PushFn;

pub struct Condition<'a, M> {
    push: PushFn<'a>,
    marker: PhantomData<fn() -> M>,
}

impl<'a, M> Condition<'a, M> {
    pub(crate) fn new(push: impl FnOnce(&mut PgQueryBuilder) + Send + 'a) -> Self {
        Self {
            push: Box::new(push),
            marker: PhantomData,
        }
    }

    #[must_use]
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

    #[must_use]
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

    #[must_use]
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
