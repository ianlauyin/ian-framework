#[macro_export]
macro_rules! select_one {
    ($exec:expr, &[$($cond:expr),* $(,)?] $(,)?) => {
        $crate::db::__private::select_one($exec, [$($cond),*])
    };
    ($exec:expr, $cond:expr $(,)?) => {
        $crate::db::__private::select_one($exec, $cond)
    };
}

#[macro_export]
macro_rules! select_all {
    ($exec:expr, &[$($cond:expr),* $(,)?] $(,)?) => {
        $crate::db::__private::select_all($exec, [$($cond),*])
    };
    ($exec:expr, $cond:expr $(,)?) => {
        $crate::db::__private::select_all($exec, $cond)
    };
}

#[macro_export]
macro_rules! insert {
    ($exec:expr, $model:expr $(,)?) => {
        $crate::db::__private::insert($exec, $model)
    };
}

#[macro_export]
macro_rules! insert_batch {
    ($exec:expr, $models:expr $(,)?) => {
        $crate::db::__private::insert_batch($exec, $models)
    };
}

#[macro_export]
macro_rules! update {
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
