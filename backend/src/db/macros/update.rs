#[macro_export]
macro_rules! update {
    ($exec:expr, &[$($cond:expr),* $(,)?], &[$($assign:expr),* $(,)?], returns = $($returns:tt)+) => {
        $crate::db::__private::update_returning(
            $exec,
            [$($cond),*],
            [$($assign),*],
            $crate::__db_projection!($($returns)+),
        )
    };
    ($exec:expr, &[$($cond:expr),* $(,)?], $assign:expr, returns = $($returns:tt)+) => {
        $crate::db::__private::update_returning(
            $exec,
            [$($cond),*],
            $assign,
            $crate::__db_projection!($($returns)+),
        )
    };
    ($exec:expr, $cond:expr, &[$($assign:expr),* $(,)?], returns = $($returns:tt)+) => {
        $crate::db::__private::update_returning(
            $exec,
            $cond,
            [$($assign),*],
            $crate::__db_projection!($($returns)+),
        )
    };
    ($exec:expr, $cond:expr, $assign:expr, returns = $($returns:tt)+) => {
        $crate::db::__private::update_returning(
            $exec,
            $cond,
            $assign,
            $crate::__db_projection!($($returns)+),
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
