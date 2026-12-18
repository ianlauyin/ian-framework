use std::marker::PhantomData;

use sqlx::FromRow;
use sqlx::postgres::PgRow;

use super::builder::PgQueryBuilder;
use super::model::TableModel;
use super::sql_expression::Column;
use super::sql_expression::push_columns;
use super::sql_expression::push_ident;

pub trait Returning<M> {
    type Output: for<'r> FromRow<'r, PgRow> + Send + Unpin;

    fn push_columns(&self, builder: &mut PgQueryBuilder);
}

pub struct FullRow<M>(PhantomData<fn() -> M>);

impl<M> FullRow<M> {
    pub const fn of() -> Self {
        Self(PhantomData)
    }
}

impl<M: TableModel> Returning<M> for FullRow<M> {
    type Output = M;

    fn push_columns(&self, builder: &mut PgQueryBuilder) {
        push_columns(builder, M::COLUMNS);
    }
}

macro_rules! impl_returning_tuple {
    ($(($col:ident, $value:ident)),+) => {
        impl<M, $($value),+> Returning<M> for ($(Column<M, $value>,)+)
        where
            ($($value,)+): for<'r> FromRow<'r, PgRow> + Send + Unpin,
        {
            type Output = ($($value,)+);

            fn push_columns(&self, builder: &mut PgQueryBuilder) {
                let ($($col,)+) = *self;
                for (index, name) in [$($col.name()),+].into_iter().enumerate() {
                    if index > 0 {
                        builder.push(", ");
                    }
                    push_ident(builder, name);
                }
            }
        }
    };
}

impl_returning_tuple!((c1, V1));
impl_returning_tuple!((c1, V1), (c2, V2));
impl_returning_tuple!((c1, V1), (c2, V2), (c3, V3));
impl_returning_tuple!((c1, V1), (c2, V2), (c3, V3), (c4, V4));
impl_returning_tuple!((c1, V1), (c2, V2), (c3, V3), (c4, V4), (c5, V5));
impl_returning_tuple!((c1, V1), (c2, V2), (c3, V3), (c4, V4), (c5, V5), (c6, V6));
impl_returning_tuple!(
    (c1, V1),
    (c2, V2),
    (c3, V3),
    (c4, V4),
    (c5, V5),
    (c6, V6),
    (c7, V7)
);
impl_returning_tuple!(
    (c1, V1),
    (c2, V2),
    (c3, V3),
    (c4, V4),
    (c5, V5),
    (c6, V6),
    (c7, V7),
    (c8, V8)
);
