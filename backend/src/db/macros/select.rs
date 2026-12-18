#[macro_export]
macro_rules! select_optional {
    ($exec:expr, &[$($cond:expr),* $(,)?], returns = $($returns:tt)+) => {
        $crate::db::__private::select_optional($exec, [$($cond),*], $crate::__db_projection!($($returns)+))
    };
    ($exec:expr, $cond:expr, returns = $($returns:tt)+) => {
        $crate::db::__private::select_optional($exec, $cond, $crate::__db_projection!($($returns)+))
    };
    ($exec:expr, &[$($cond:expr),* $(,)?] $(,)?) => {
        $crate::db::__private::select_optional($exec, [$($cond),*], $crate::__db_projection!())
    };
    ($exec:expr, $cond:expr $(,)?) => {
        $crate::db::__private::select_optional($exec, $cond, $crate::__db_projection!())
    };
}

#[macro_export]
macro_rules! select_optional_for_update {
    ($tx:expr, &[$($cond:expr),* $(,)?], returns = $($returns:tt)+) => {
        $crate::db::__private::select_optional_for_update(
            $tx,
            [$($cond),*],
            $crate::__db_projection!($($returns)+),
        )
    };
    ($tx:expr, $cond:expr, returns = $($returns:tt)+) => {
        $crate::db::__private::select_optional_for_update(
            $tx,
            $cond,
            $crate::__db_projection!($($returns)+),
        )
    };
    ($tx:expr, &[$($cond:expr),* $(,)?] $(,)?) => {
        $crate::db::__private::select_optional_for_update($tx, [$($cond),*], $crate::__db_projection!())
    };
    ($tx:expr, $cond:expr $(,)?) => {
        $crate::db::__private::select_optional_for_update($tx, $cond, $crate::__db_projection!())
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
            $crate::__db_projection!($($returns)+),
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
            $crate::__db_projection!($($returns)+),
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
            $crate::__db_projection!(),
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
            $crate::__db_projection!(),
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
            $crate::__db_projection!($($returns)+),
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
            $crate::__db_projection!($($returns)+),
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
            $crate::__db_projection!(),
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
            $crate::__db_projection!(),
        )
    };
}
