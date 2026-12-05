mod delete;
mod insert;
mod select;
mod update;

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

#[macro_export]
macro_rules! sql {
    ($sql:expr $(, $arg:expr)* $(,)?) => {{
        let query = $crate::db::__private::raw($sql);
        $(let query = query.bind($arg);)*
        query
    }};
}
