# Cross rules of `ian-lint`

The ajax tree is `util/ajax/api` directly in a src folder. The API router is `router/api` directly in a src folder. A cross rule is a `project_structure` rule that checks the frontend against the backend (`../../linters-and-rule-lists.md`): the src folders are `src` of the frontend package and `src` of the backend crate.

The text of a diagnostic names a backend file as "the backend file" with a path that is relative to the backend crate, such as `src/error_message.rs`. It does not show the folder of the crate, because `lint.config.json` can give a different folder (`../../core/program.md`).

## Comparison of types

`api-sync` and `shared-type-sync` compare an interface with a struct that has named fields, and an `enum` with a backend enum that has only unit variants. `TypeSync` in `linter/project/src/file/type_sync.rs` does this for the two rules. Each rule selects the pairs of types.

- The interface has the same field names as the struct, and the `enum` has the same string values as the backend enum. The names are the names in the JSON: the comparison reads `rename_all` and `rename`. Trade-off: an acronym in a name is one word, but serde makes a word of each letter. Thus `HTTPServer` in `snake_case` is `http_server` for the rule and `h_t_t_p_server` for serde. For a type with `Deserialize` and no `Serialize`, such as a request, they are the names that serde reads. For each other type, they are the names that serde writes. An additional field is an error, other than the field of a serde tag (`shared-type-sync`). The names of the enum members are not compared. `no-serde-flatten-skip` stops `flatten` and the `skip` attributes (`../../shared_rule/rs.md`), so the comparison does not read them.
- The type of a field agrees with the Rust type: `string` for `String`, `Uuid`, `DateTime`, and `NaiveDate`, `number` for a number, `boolean` for `bool`, `T | null` for `Option<T>`, `T[]` for `Vec<T>`, and `T` for `Box<T>`. An optional field, `name?`, does not agree with `Option<T>`, and also not with a field that has `default`.
- A custom type is a struct or an enum of the backend file, or a type that the backend file imports from the crate. It has the same name in the frontend. The comparison does not open the file of an imported type, because `plain-serde-type` makes sure that it is a struct or an enum (`../../shared_rule/rs_structure.md`).
- A custom type that the backend file imports from the crate is in `src/shared_type`. A type from a different folder, such as `src/model`, is an error. The frontend file imports the type from the file with the same path in `util/ajax/shared-type`, with an alias path or a relative path.
- The type is not compared for an unknown Rust type, such as a map, and for a field with `with`, `serialize_with`, or `deserialize_with`.
- A custom type with type arguments, such as `Page<Item>`, is an error. A generic type that is not in the contract with the frontend, such as the JSON of an external service, is permitted.
- Trade-off: the comparison compares the text of a type, without the spaces and the line breaks. Thus `null | string` and `Array<string>` do not agree with the backend, although they are the same types.

## `api-sync`

- `api-sync` is a cross rule. It has the checks of the ajax files, and it reads each TypeScript file below `util/ajax`. `ajax-import` and `framework-import` are different rules, because they check the other files (`ts.md`).
- The name of each file below `util/ajax`, the text before its first `.`, is in `kebab-case`. `file-name` does not check these files. The name of a folder is not checked.
- A service file is a file in the ajax tree that is not a `.d.ts` file. Its route file is the `.rs` file with the same path in the API router, with `_` for each `-`: `client-group.ts` and `client_group.rs`. The checks below are only for a service file.
- Each service file has a route file. So one service file has the calls of all the handlers of its route file, and a service file in a folder with the name of the route file, such as `client/list.ts` for `client.rs`, is an error. A route file and a handler do not need a call in the frontend. The fix is to remove the service file. This check also runs when the backend has no API router.
- Each exported function declaration has the name `{name}{handler}Ajax`. `{name}` is the path of the service file in `camelCase`, and a `/`, a `-`, and a `_` each start a new word. The handler part starts a new word, and it can be empty. A service file with no exported function declaration is an error.
- The handler part is the name of an `async fn` at the top level of the route file, in snake case. When it is empty, the handler has the name of the route file.
- When the handler has a parameter `Json<T>`, the function has a parameter `request` with the type of `T`. A `Query` parameter, a `Path` parameter, and the other parameters of the function are not compared.
- The return type of the function is `Promise<T>` for a handler that returns `Json<T>`, and `Promise<null>` for a handler that returns `Json<()>`, `StatusCode`, or `HeaderMap`. The return type of the handler can be in a `Result`. In a tuple, only the last item can be a body: `(StatusCode, Json<T>)` gives `Promise<T>`. A return type that does not show its body, such as `impl IntoResponse` or `Response`, is not compared.
- `T` agrees as the type of a field agrees ("Comparison of types"). Thus a type that the route file imports from the crate is in `src/shared_type`, and the service file imports it from `util/ajax/shared-type`. A type that is not known, such as a map, is not compared.
- It checks each call of `ajax` and of `upload`. The first argument is a string literal. That text is the path literal of a `.route(...)` call in the route file. `/api` at the start of the path of `upload` is removed first, because `upload` does not add it.
- The method of `ajax` is its second argument, and the method of `upload` is `POST`. The route has a `get`, `post`, `put`, `delete`, or `patch` call with that method in its second argument. A method that is not a string literal is not checked.
- The rule compares text. A route in a `nest` call has only a part of the path, so it does not agree.
- An enum with a serde `tag` in the route file is an error at line 1 of the service file. The enum and the structs of its variants are in `src/shared_type`, because only `shared-type-sync` compares the tags.
- An exported type alias is an error, also when the route file has a type with its name. A type alias that is not exported is permitted.
- Each interface and enum at the top level of the service file, also one that is not exported, has a struct or an enum with the same name at the top level of the route file. The two types agree ("Comparison of types"). An interface or an enum of a different kind than its backend type is not compared.
- Without a route file, the functions, the calls, and the types are not checked, because the absent route file is the error.
- An ignore comment does not stop the rule (`../../core/ignore-comment.md`). A cross rule does not run on a project that has only a frontend.

## `error-message-sync`

- It is a cross rule. It reads the string constants at the top level of `error_message.rs` directly in a src folder, and the string values of the enum `ErrorMessage` in `util/ajax/error-message.ts`. Each value of one list is in the other list. A constant that is not in the enum gives a diagnostic at the enum. Each of the two files that is absent gives a diagnostic at line 1 of `src/util/ajax/error-message.ts`, and then the values are not compared. When the frontend file has no enum `ErrorMessage`, each constant gives a diagnostic at line 1. An ignore comment does not stop it.

## `shared-type-sync`

- It is a cross rule. It compares the files of `src/util/ajax/shared-type` in the frontend with the files of `src/shared_type` in the backend. It reads no other file of the backend.
- Each `.ts` file has a `.rs` file with the same path, with `_` for each `-`. A `.d.ts` file is not checked. Each `.rs` file that has a type with `derive(Serialize)` or `derive(Deserialize)` has a `.ts` file. Thus a module file with no such type has no pair. A `.rs` file with no `.ts` file gives a diagnostic at the folder `src/util/ajax/shared-type`, also when the frontend does not have this folder.
- Each interface, `enum`, and type alias at the top level of the `.ts` file has a backend type with the same name in the `.rs` file: an interface for a struct with named fields, an `enum` for an enum with only unit variants, and a type alias for an enum with data. Each type with `derive(Serialize)` or `derive(Deserialize)` at the top level of the `.rs` file has a type with the same name in the `.ts` file.
- The two types agree ("Comparison of types"). Trade-off: the members of a type alias are not compared.
- When a variant of an enum with `tag` and no `content` in `src/shared_type` has a struct, `Life(LifePlan)`, the interface of the struct also has the field of the tag: `category: PolicyPlanCategory.Life`. The type is the name of the tag enum (see below) and the name of the variant. The enum can be in a different file than the struct. Trade-off: the rule finds the struct only by its name, so a struct can be in only one variant.
- An `enum` can have the tag values of a backend enum with `tag` in the `.rs` file. Its name is the name of the backend enum and the name of the tag in `PascalCase`: `PaymentTermType` for the tag `type` of `PaymentTerm`. Its values agree with the variants of the backend enum. With a different name, it is an error.
- An ignore comment does not stop the rule.
