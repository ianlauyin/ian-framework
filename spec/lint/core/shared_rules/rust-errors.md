# Rust errors

- `result-type`: A fallible function returns `Result<T, Exception>`. A `Result` with no type argument is an error.
- `result-type`: It checks a function at the top level, a method of an inherent impl, and a method of a trait definition. A method of a trait impl is not checked. It reads each `Result` at each depth of the return type, such as the `Result` in `impl Future<Output = Result<T, E>>`, `Pin<Box<dyn Stream<Item = Result<T, E>>>>`, and `Option<Result<T, E>>`.
- `result-type`: A function that must return a different error type for an external crate has an ignore comment (`ian-lint-ignore --rule result-type: <why>`): `broadcast_sse`, and the functions of the macro crate that return `syn::Result`.
- `exception-code`: A string literal error code in `exception!` is an error. A string literal as the first argument of a `with_code` method call is also an error.
- `no-panic`: It finds the methods `unwrap`, `expect`, `unwrap_err`, `expect_err`, and `unwrap_unchecked`, and the macros `panic!`, `unreachable!`, `todo!`, `unimplemented!`, `assert!`, `assert_eq!`, and `assert_ne!`. A method call with one of these names is an error on each receiver type. `unwrap_or` and the other methods are not errors. `debug_assert!` is not an error, because a release build does not have it.
- `no-panic`: A call by a path is also an error: a path of two or more names that ends with one of the methods, such as `Option::unwrap(value)`, and `process::exit` and `process::abort`. A function that is imported and called by one name is not found.
- `no-panic`: An index and a slice, such as `list[0]` and `&list[1..]`, are errors. An index into an array of a fixed size has an ignore comment with the reason, so the code has no `get` and no added branch.
- `no-panic`: A `const` item is not checked, because the compiler evaluates it and a panic there stops the build. Each file is checked, also `main.rs`.
- `exception-message`: It checks `router/api.rs` and the files below `router/api` in the src folder. The message of `exception!` is a path that ends with `error_message::NAME`. The message is the argument that is not `severity = ...`, `code = ...`, or `source = ...`.
