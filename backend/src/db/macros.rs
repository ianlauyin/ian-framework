mod delete;
mod insert;
mod select;
mod update;

#[doc(hidden)]
#[macro_export]
macro_rules! __db_projection {
    () => {
        $crate::db::__private::FullRow::of()
    };
    ([$($col:expr),+ $(,)?] $(,)?) => {
        ($($col,)+)
    };
}

#[macro_export]
macro_rules! raw_sql {
    ($sql:expr $(, $arg:expr)* $(,)?) => {{
        let query = $crate::db::__private::raw($sql);
        $(let query = query.bind($arg);)*
        query
    }};
}
