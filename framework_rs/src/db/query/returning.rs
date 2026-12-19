use std::marker::PhantomData;

use sqlx::FromRow;
use sqlx::postgres::PgRow;

use crate::db::expr::column::Column;
use crate::db::model::Model;
use crate::db::query::builder::PgQueryBuilder;
use crate::db::query::builder::push_columns;

pub trait Returning<M> {
    type Output: for<'r> FromRow<'r, PgRow> + Send + Unpin;

    fn names(&self) -> Vec<&'static str>;

    fn push_columns(&self, builder: &mut PgQueryBuilder) {
        push_columns(builder, &self.names());
    }
}

pub struct Whole<M>(PhantomData<fn() -> M>);

impl<M> Whole<M> {
    pub const fn of() -> Self {
        Self(PhantomData)
    }
}

impl<M: Model> Returning<M> for Whole<M> {
    type Output = M;

    fn names(&self) -> Vec<&'static str> {
        M::COLUMNS.to_vec()
    }
}

macro_rules! impl_returning_tuple {
    ($(($col:ident, $value:ident)),+) => {
        impl<M, $($value),+> Returning<M> for ($(Column<M, $value>,)+)
        where
            ($($value,)+): for<'r> FromRow<'r, PgRow> + Send + Unpin,
        {
            type Output = ($($value,)+);

            fn names(&self) -> Vec<&'static str> {
                let ($($col,)+) = *self;
                vec![$($col.name()),+]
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

#[doc(hidden)]
#[macro_export]
macro_rules! __db_returns {
    () => {
        $crate::db::__private::Whole::of()
    };
    ([$($col:expr),+ $(,)?] $(,)?) => {
        ($($col,)+)
    };
}
