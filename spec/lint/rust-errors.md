# Rust errors

- `result-type`: A fallible function returns `Result<T, Exception>`. A `Result` with no type argument is an error. A test file is not checked.
- `exception-code`: A string literal error code in `exception!` is an error. A test file is not checked.
- `exception-new`: `Exception::__new` is an error. The framework ruleset allows `exception.rs`. The project ruleset checks every file.
- `no-panic`: The two rulesets run it. It finds `unwrap`, `expect`, `panic!`, `unreachable!`, and `todo!`. A method call with the name `unwrap` or `expect` is an error on each receiver type. `unwrap_or` and the other methods are not errors. An index is not checked.
- `no-panic`: A `const` item is not checked, because the compiler evaluates it and a panic there stops the build. A test file is not checked. The project ruleset does not check `main.rs` directly in the src folder. The framework ruleset checks each file that is not a test file.
