#[macro_export]
macro_rules! select_all {
    (@limit) => {
        ::core::option::Option::None
    };
    (@limit $limit:expr) => {
        ::core::option::Option::Some($limit)
    };
    (
        $exec:expr,
        &[$($cond:expr),* $(,)?]
        $(, order_by = &[$($order:expr),* $(,)?])?
        $(, limit = $limit:expr)?
        $(,)?
    ) => {
        $crate::db::__private::select_all(
            $exec,
            [$($cond),*],
            [$($($order),*)?],
            $crate::select_all!(@limit $($limit)?),
        )
    };
    (
        $exec:expr,
        $cond:expr
        $(, order_by = &[$($order:expr),* $(,)?])?
        $(, limit = $limit:expr)?
        $(,)?
    ) => {
        $crate::db::__private::select_all(
            $exec,
            $cond,
            [$($($order),*)?],
            $crate::select_all!(@limit $($limit)?),
        )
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
