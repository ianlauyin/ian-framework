#[doc(hidden)]
#[macro_export]
macro_rules! redis_get {
    ($redis:expr, $key:expr $(,)?) => {
        $crate::redis::__private::get($redis, $key)
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! redis_set {
    ($redis:expr, $key:expr, $value:expr $(,)?) => {
        $crate::redis::__private::set($redis, $key, $value, ::core::option::Option::None)
    };
    ($redis:expr, $key:expr, $value:expr, ttl = $ttl:expr $(,)?) => {
        $crate::redis::__private::set($redis, $key, $value, ::core::option::Option::Some($ttl))
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! redis_delete {
    ($redis:expr, $key:expr $(,)?) => {
        $crate::redis::__private::delete($redis, $key)
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! redis_set_add {
    ($redis:expr, $key:expr, $member:expr $(,)?) => {
        $crate::redis::__private::set_add($redis, $key, $member)
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! redis_set_remove {
    ($redis:expr, $key:expr, $member:expr $(,)?) => {
        $crate::redis::__private::set_remove($redis, $key, $member)
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! redis_set_members {
    ($redis:expr, $key:expr $(,)?) => {
        $crate::redis::__private::set_members($redis, $key)
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! redis_set_contains {
    ($redis:expr, $key:expr, $member:expr $(,)?) => {
        $crate::redis::__private::set_contains($redis, $key, $member)
    };
}
