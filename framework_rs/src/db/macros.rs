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
macro_rules! insert {
    ($exec:expr, $model:expr, returns = $($returns:tt)+) => {
        $crate::db::__private::insert($exec, $model, $crate::__db_returns!($($returns)+))
    };
    ($exec:expr, $model:expr $(,)?) => {
        $crate::db::__private::insert($exec, $model, $crate::__db_returns!())
    };
}

#[macro_export]
macro_rules! insert_or_ignore {
    ($exec:expr, $model:expr, returns = $($returns:tt)+) => {
        $crate::db::__private::insert_or_ignore($exec, $model, $crate::__db_returns!($($returns)+))
    };
    ($exec:expr, $model:expr $(,)?) => {
        $crate::db::__private::insert_or_ignore($exec, $model, $crate::__db_returns!())
    };
}

#[macro_export]
macro_rules! insert_batch {
    ($exec:expr, $models:expr, returns = $($returns:tt)+) => {
        $crate::db::__private::insert_batch_returning(
            $exec,
            $models,
            $crate::__db_returns!($($returns)+),
        )
    };
    ($exec:expr, $models:expr $(,)?) => {
        $crate::db::__private::insert_batch($exec, $models)
    };
}

#[macro_export]
macro_rules! update {
    ($exec:expr, &[$($cond:expr),* $(,)?], &[$($assign:expr),* $(,)?], returns = $($returns:tt)+) => {
        $crate::db::__private::update_returning(
            $exec,
            [$($cond),*],
            [$($assign),*],
            $crate::__db_returns!($($returns)+),
        )
    };
    ($exec:expr, &[$($cond:expr),* $(,)?], $assign:expr, returns = $($returns:tt)+) => {
        $crate::db::__private::update_returning(
            $exec,
            [$($cond),*],
            $assign,
            $crate::__db_returns!($($returns)+),
        )
    };
    ($exec:expr, $cond:expr, &[$($assign:expr),* $(,)?], returns = $($returns:tt)+) => {
        $crate::db::__private::update_returning(
            $exec,
            $cond,
            [$($assign),*],
            $crate::__db_returns!($($returns)+),
        )
    };
    ($exec:expr, $cond:expr, $assign:expr, returns = $($returns:tt)+) => {
        $crate::db::__private::update_returning(
            $exec,
            $cond,
            $assign,
            $crate::__db_returns!($($returns)+),
        )
    };
    ($exec:expr, &[$($cond:expr),* $(,)?], &[$($assign:expr),* $(,)?] $(,)?) => {
        $crate::db::__private::update($exec, [$($cond),*], [$($assign),*])
    };
    ($exec:expr, &[$($cond:expr),* $(,)?], $assign:expr $(,)?) => {
        $crate::db::__private::update($exec, [$($cond),*], $assign)
    };
    ($exec:expr, $cond:expr, &[$($assign:expr),* $(,)?] $(,)?) => {
        $crate::db::__private::update($exec, $cond, [$($assign),*])
    };
    ($exec:expr, $cond:expr, $assign:expr $(,)?) => {
        $crate::db::__private::update($exec, $cond, $assign)
    };
}

#[macro_export]
macro_rules! delete {
    ($exec:expr, &[$($cond:expr),* $(,)?], returns = $($returns:tt)+) => {
        $crate::db::__private::delete_returning(
            $exec,
            [$($cond),*],
            $crate::__db_returns!($($returns)+),
        )
    };
    ($exec:expr, $cond:expr, returns = $($returns:tt)+) => {
        $crate::db::__private::delete_returning($exec, $cond, $crate::__db_returns!($($returns)+))
    };
    ($exec:expr, &[$($cond:expr),* $(,)?] $(,)?) => {
        $crate::db::__private::delete($exec, [$($cond),*])
    };
    ($exec:expr, $cond:expr $(,)?) => {
        $crate::db::__private::delete($exec, $cond)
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
