use std::marker::PhantomData;

use crate::db::query::builder::PgQueryBuilder;
use crate::db::query::builder::push_ident;

pub struct Order<M> {
    column: &'static str,
    desc: bool,
    marker: PhantomData<fn() -> M>,
}

impl<M> Order<M> {
    pub(super) const fn new(column: &'static str, desc: bool) -> Self {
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
