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
macro_rules! redis_add {
    ($redis:expr, $key:expr, $member:expr $(,)?) => {
        $crate::redis::__private::add($redis, $key, $member)
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! redis_remove {
    ($redis:expr, $key:expr, $member:expr $(,)?) => {
        $crate::redis::__private::remove($redis, $key, $member)
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! redis_members {
    ($redis:expr, $key:expr $(,)?) => {
        $crate::redis::__private::members($redis, $key)
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! redis_contains {
    ($redis:expr, $key:expr, $member:expr $(,)?) => {
        $crate::redis::__private::contains($redis, $key, $member)
    };
}
