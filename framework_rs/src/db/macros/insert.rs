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
