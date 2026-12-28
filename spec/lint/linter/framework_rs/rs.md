# Rust rules of `ian-lint-framework-rs`

## `env-access`

- `std::env` is allowed only in `src/env.rs`, which has the env helpers. A file in `tests/` is not checked, because a test can read a test URL or set an env value.
- The rule does not check `env!` and `option_env!`, because the compiler reads these values.

## `no-panic`

The project linter has the same rule with one exception (`../project/rs.md`).

- It checks each file in `src`.
- It finds the methods `unwrap`, `expect`, `unwrap_err`, `expect_err`, and `unwrap_unchecked`, and the macros `panic!`, `unreachable!`, `todo!`, `unimplemented!`, `assert!`, `assert_eq!`, and `assert_ne!`. A method call with one of these names is an error on each receiver type. `unwrap_or` and the other methods are not errors. `debug_assert!` is not an error, because a release build does not have it.
- A call by a path is also an error: a path of two or more names that ends with one of the methods, such as `Option::unwrap(value)`, and `process::exit` and `process::abort`. A function that is imported and called by one name is not found.
- An index and a slice, such as `list[0]` and `&list[1..]`, are errors. An index into an array of a fixed size has an ignore comment with the reason, so the code has no `get` and no added branch.
- A `const` item is not checked, because the compiler evaluates it and a panic there stops the build. A file that is not in `src` is not checked.
