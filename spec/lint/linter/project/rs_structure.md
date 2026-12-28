# Backend structure rules of `ian-lint`

## `exception-message`

- The message of `exception!` is a path that ends with `error_message::NAME`. The message is the argument that is not `severity = ...`, `code = ...`, or `source = ...`. The code `INTERNAL_ERROR` stops the check, because the framework does not send its message to the client. Each other code is checked, also a code that the framework hides, so the linter has no list of the codes.
- It checks the functions that a router can reach. It starts at each function in a `router` folder and in a `router.rs` file, at any depth of `src`. It follows the calls to the functions of the crate that have `Exception` in the return type, then the calls of these functions, until there is no new function.
- The linter has no types, so it matches a call by name. A method call reaches each method with that name. `name()` reaches each free function with that name. `Type::name()` and `module::name()` reach the function of that type or that module file, and each function with that name when there is none. A function that is a value, such as `parse` in `.map(parse)`, is also a call. Trade-off: a function that has only the same name can give an error.
- Trade-off: a function that puts an exception in a field or in a `&mut` parameter, and does not return it, is not checked. The functions that only it calls are also not checked. A function that only the framework calls, such as `from_request_parts`, is not checked.
- An ignore comment does not stop the rule.

## `json-camel-case`

- A router file is a `router.rs` file, or a file in a folder with the name `router`, at any depth in the src folder. Each `async fn` at the top level of a router file is checked.
- A type in `Json<...>` in a parameter is a request and needs `rename_all` `camelCase` for deserialize. A type in `Json<...>` in the return type is a response and needs it for serialize. `rename_all = "camelCase"` and `rename_all(serialize = ..., deserialize = ...)` are both read.
- Generic arguments inside `Json` are checked, such as `Vec<Item>`. `Json` can be at any depth in the type, such as `(StatusCode, Json<Item>)`.
- The types in the fields of a checked type are also checked, at any depth, because serde does not apply `rename_all` to the type of a field. The rule does not read the `skip` attributes, because `no-serde-flatten-skip` stops them (`../../shared_rule/rs.md`).
- A tuple struct, and an enum with only unit variants, have no keys and do not need `rename_all`. The types in the fields of a tuple struct are checked. The rule does not check `rename_all_fields` of an enum.
- The type is a struct or an enum in the file that names it, or a type that this file imports with a `use` that starts with `crate`. An imported type is in the file of that module path, or in its `mod.rs`. A type from a different place is not checked.
- The diagnostic is at the type, one time for a request and one time for a response. An ignore comment at the type stops it, but the types in its fields are still checked.

## `router-folder`

`project_structure.md` tells which folder is the API router.

- Each feature is one file directly in the API router. The file has the routes, the handlers, and the JSON types of the feature.
- A folder directly in the API router that has a `.rs` file at any depth is an error, and it gives one diagnostic. The contents of the files are not checked. A `router` folder at a different place is not checked.
