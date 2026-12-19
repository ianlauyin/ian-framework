pub(crate) mod assignment;
pub(crate) mod column;
pub(crate) mod condition;
pub(crate) mod order;
pub(crate) mod value;

use crate::db::query::builder::PgQueryBuilder;

type PushFn<'a> = Box<dyn FnOnce(&mut PgQueryBuilder) + Send + 'a>;
