#[macro_export]
macro_rules! select_one {
    ($exec:expr, &[$($cond:expr),* $(,)?], returns = $($returns:tt)+) => {
        $crate::db::__private::select_one($exec, [$($cond),*], $crate::__db_returns!($($returns)+))
    };
    ($exec:expr, $cond:expr, returns = $($returns:tt)+) => {
        $crate::db::__private::select_one($exec, $cond, $crate::__db_returns!($($returns)+))
    };
    ($exec:expr, &[$($cond:expr),* $(,)?] $(,)?) => {
        $crate::db::__private::select_one($exec, [$($cond),*], $crate::__db_returns!())
    };
    ($exec:expr, $cond:expr $(,)?) => {
        $crate::db::__private::select_one($exec, $cond, $crate::__db_returns!())
    };
}

#[macro_export]
macro_rules! select_one_for_update {
    ($tx:expr, &[$($cond:expr),* $(,)?], returns = $($returns:tt)+) => {
        $crate::db::__private::select_one_for_update(
            $tx,
            [$($cond),*],
            $crate::__db_returns!($($returns)+),
        )
    };
    ($tx:expr, $cond:expr, returns = $($returns:tt)+) => {
        $crate::db::__private::select_one_for_update(
            $tx,
            $cond,
            $crate::__db_returns!($($returns)+),
        )
    };
    ($tx:expr, &[$($cond:expr),* $(,)?] $(,)?) => {
        $crate::db::__private::select_one_for_update($tx, [$($cond),*], $crate::__db_returns!())
    };
    ($tx:expr, $cond:expr $(,)?) => {
        $crate::db::__private::select_one_for_update($tx, $cond, $crate::__db_returns!())
    };
}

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
        , returns = $($returns:tt)+
    ) => {
        $crate::db::__private::select_all(
            $exec,
            [$($cond),*],
            [$($($order),*)?],
            $crate::select_all!(@limit $($limit)?),
            $crate::__db_returns!($($returns)+),
        )
    };
    (
        $exec:expr,
        $cond:expr
        $(, order_by = &[$($order:expr),* $(,)?])?
        $(, limit = $limit:expr)?
        , returns = $($returns:tt)+
    ) => {
        $crate::db::__private::select_all(
            $exec,
            $cond,
            [$($($order),*)?],
            $crate::select_all!(@limit $($limit)?),
            $crate::__db_returns!($($returns)+),
        )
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
            $crate::__db_returns!(),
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
            $crate::__db_returns!(),
        )
    };
}

#[macro_export]
macro_rules! select_all_for_update {
    (@limit) => {
        ::core::option::Option::None
    };
    (@limit $limit:expr) => {
        ::core::option::Option::Some($limit)
    };
    (
        $tx:expr,
        &[$($cond:expr),* $(,)?]
        $(, order_by = &[$($order:expr),* $(,)?])?
        $(, limit = $limit:expr)?
        , returns = $($returns:tt)+
    ) => {
        $crate::db::__private::select_all_for_update(
            $tx,
            [$($cond),*],
            [$($($order),*)?],
            $crate::select_all_for_update!(@limit $($limit)?),
            $crate::__db_returns!($($returns)+),
        )
    };
    (
        $tx:expr,
        $cond:expr
        $(, order_by = &[$($order:expr),* $(,)?])?
        $(, limit = $limit:expr)?
        , returns = $($returns:tt)+
    ) => {
        $crate::db::__private::select_all_for_update(
            $tx,
            $cond,
            [$($($order),*)?],
            $crate::select_all_for_update!(@limit $($limit)?),
            $crate::__db_returns!($($returns)+),
        )
    };
    (
        $tx:expr,
        &[$($cond:expr),* $(,)?]
        $(, order_by = &[$($order:expr),* $(,)?])?
        $(, limit = $limit:expr)?
        $(,)?
    ) => {
        $crate::db::__private::select_all_for_update(
            $tx,
            [$($cond),*],
            [$($($order),*)?],
            $crate::select_all_for_update!(@limit $($limit)?),
            $crate::__db_returns!(),
        )
    };
    (
        $tx:expr,
        $cond:expr
        $(, order_by = &[$($order:expr),* $(,)?])?
        $(, limit = $limit:expr)?
        $(,)?
    ) => {
        $crate::db::__private::select_all_for_update(
            $tx,
            $cond,
            [$($($order),*)?],
            $crate::select_all_for_update!(@limit $($limit)?),
            $crate::__db_returns!(),
        )
    };
}
