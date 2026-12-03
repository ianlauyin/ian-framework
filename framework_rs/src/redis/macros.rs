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
