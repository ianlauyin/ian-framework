#[macro_export]
macro_rules! delete {
    ($exec:expr, &[$($cond:expr),* $(,)?], returns = $($returns:tt)+) => {
        $crate::db::__private::delete_returning(
            $exec,
            [$($cond),*],
            $crate::__db_projection!($($returns)+),
        )
    };
    ($exec:expr, $cond:expr, returns = $($returns:tt)+) => {
        $crate::db::__private::delete_returning($exec, $cond, $crate::__db_projection!($($returns)+))
    };
    ($exec:expr, &[$($cond:expr),* $(,)?] $(,)?) => {
        $crate::db::__private::delete($exec, [$($cond),*])
    };
    ($exec:expr, $cond:expr $(,)?) => {
        $crate::db::__private::delete($exec, $cond)
    };
}
