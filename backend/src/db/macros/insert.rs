#[macro_export]
macro_rules! insert {
    ($exec:expr, $model:expr, returns = $($returns:tt)+) => {
        $crate::db::__private::insert($exec, $model, $crate::__db_projection!($($returns)+))
    };
    ($exec:expr, $model:expr $(,)?) => {
        $crate::db::__private::insert($exec, $model, $crate::__db_projection!())
    };
}

#[macro_export]
macro_rules! insert_on_conflict_do_nothing {
    ($exec:expr, $model:expr, returns = $($returns:tt)+) => {
        $crate::db::__private::insert_on_conflict_do_nothing($exec, $model, $crate::__db_projection!($($returns)+))
    };
    ($exec:expr, $model:expr $(,)?) => {
        $crate::db::__private::insert_on_conflict_do_nothing($exec, $model, $crate::__db_projection!())
    };
}

#[macro_export]
macro_rules! insert_batch {
    ($exec:expr, $models:expr, returns = $($returns:tt)+) => {
        $crate::db::__private::insert_batch_returning(
            $exec,
            $models,
            $crate::__db_projection!($($returns)+),
        )
    };
    ($exec:expr, $models:expr $(,)?) => {
        $crate::db::__private::insert_batch($exec, $models)
    };
}
