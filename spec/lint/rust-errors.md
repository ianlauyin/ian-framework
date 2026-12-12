# Rust errors

- `result-type`: A fallible function returns `Result<T, Exception>`. A `Result` with no type argument is an error. A test file is not checked.
- `exception-code`: A string literal error code in `exception!` is an error. A test file is not checked.
- `exception-new`: `Exception::__new` is an error. The framework ruleset allows `exception.rs`. The project ruleset checks every file.
- `no-panic`: The two rulesets run it. It finds `unwrap`, `expect`, `panic!`, `unreachable!`, `todo!`, and `unimplemented!`. A method call with the name `unwrap` or `expect` is an error on each receiver type. `unwrap_or` and the other methods are not errors.
- `no-panic`: The project ruleset also finds an index and a slice, such as `list[0]` and `&list[1..]`. The framework ruleset does not, because the framework has indexes into arrays of a fixed size. Trade-off: `get` on such an array is more code and one more branch.
- `no-panic`: A `const` item is not checked, because the compiler evaluates it and a panic there stops the build. A test file is not checked. Each other file is checked, also `main.rs`.
- `exception-message`: Only the `project` ruleset runs it. It checks `router/api.rs` and the files below `router/api` in the src folder. The message of `exception!` is a path that ends with `error_message::NAME`. The message is the argument that is not `severity = ...`, `code = ...`, or `source = ...`. A test file is not checked.
