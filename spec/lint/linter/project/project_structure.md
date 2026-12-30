# Cross rules of `ian-lint`

The ajax tree is `util/ajax/api` directly in a src folder. The API router is `router/api` directly in a src folder. A cross rule is a `project_structure` rule that checks the frontend against the backend (`../../linters-and-rule-lists.md`): the src folders are `src` of the frontend package and `src` of the backend crate.

The text of a diagnostic names a backend file as "the backend file" with a path that is relative to the backend crate, such as `src/error_message.rs`. It does not show the folder of the crate, because `lint.config.json` can give a different folder (`../../core/program.md`).

## Comparison of types

`ajax-backend-sync`, `shared-type-sync`, and `view-sync` compare an interface with a struct that has named fields, and an `enum` with a backend enum that has only unit variants. `TypeSync` in `linter/project/src/file/type_sync.rs` does this for the three rules. Each rule selects the pairs of types.

- The interface has the same field names as the struct, and the `enum` has the same string values as the backend enum. The names are the names in the JSON: the comparison reads `rename_all` and `rename`. Trade-off: an acronym in a name is one word, but serde makes a word of each letter. Thus `HTTPServer` in `snake_case` is `http_server` for the rule and `h_t_t_p_server` for serde. For a type with `Deserialize` and no `Serialize`, such as a request, they are the names that serde reads. For each other type, they are the names that serde writes. When a variant of a backend enum with `tag` and no `content` has the struct, the interface also has the field of the tag. The names of the enum members are not compared. `no-serde-flatten-skip` stops `flatten` and the `skip` attributes (`../../shared_rule/rs.md`), so the comparison does not read them.
- The type of a field agrees with the Rust type: `string` for `String`, `Uuid`, `DateTime`, and `NaiveDate`, `number` for a number, `boolean` for `bool`, `T | null` for `Option<T>`, `T[]` for `Vec<T>`, and `T` for `Box<T>`. An optional field, `name?`, does not agree with `Option<T>`, and also not with a field that has `default`.
- A custom type is a struct or an enum of the backend file, or a type that the backend file imports from the crate. The comparison does not open the file of an imported type, because `plain-serde-type` makes sure that it is a struct or an enum (`../../shared_rule/rs_structure.md`). For a shared type, the comparison checks only the place of the type, and it does not compare the type of that field:
  - In a view file and in a service file, a custom type that the backend file imports from a crate file that is not in `view` is a shared type. The frontend file imports its name from `util/ajax/shared-type.ts`, with an alias path or a relative path.
  - In `shared-type.ts`, each custom type is a shared type. The file declares its name, also as a type alias.
- A custom type of the backend file itself, or of a backend view, is not a shared type. It has the same name in the frontend, and the type of the field is compared.
- The type is also not compared for an unknown Rust type, such as a map, for a tag, and for a field with `with`, `serialize_with`, or `deserialize_with`.
- Trade-off: the comparison compares the text of a type. Thus `null | string` and `Array<string>` do not agree with the backend, although they are the same types.

## `ajax-backend-sync`

- `ajax-backend-sync` is a cross rule. It has the checks of the ajax files, and it reads each TypeScript file below `util/ajax`. `ajax-import` and `framework-import` are different rules, because they check the other files (`ts.md`).
- The name of each file below `util/ajax`, the text before its first `.`, is in `kebab-case`. `file-name` does not check these files. The name of a folder is not checked.
- A service file is a file in the ajax tree that is not a `.d.ts` file. Its route file is the `.rs` file with the same path in the API router, with `_` for each `-`: `client-group.ts` and `client_group.rs`. The checks below are only for a service file.
- Each service file has a route file. So one service file has the calls of all the handlers of its route file, and a service file in a folder with the name of the route file, such as `client/list.ts` for `client.rs`, is an error. A route file and a handler do not need a call in the frontend. The fix is to remove the service file. This check also runs when the backend has no API router.
- Each exported function declaration has the name `{name}{handler}Ajax`. `{name}` is the path of the service file in `camelCase`, and a `/`, a `-`, and a `_` each start a new word. The handler part starts a new word, and it can be empty. A service file with no exported function declaration is an error.
- The handler part is the name of an `async fn` at the top level of the route file, in snake case. When it is empty, the handler has the name of the route file.
- It checks each call of `ajax` and of `upload`. The first argument is a string literal. That text is the path literal of a `.route(...)` call in the route file. `/api` at the start of the path of `upload` is removed first, because `upload` does not add it.
- The method of `ajax` is its second argument, and the method of `upload` is `POST`. The route has a `get`, `post`, `put`, `delete`, or `patch` call with that method in its second argument. A method that is not a string literal is not checked.
- The rule compares text. A route in a `nest` call has only a part of the path, so it does not agree.
- An exported type alias is an error, also when the route file has a type with its name. A type alias that is not exported is permitted.
- Each interface and enum at the top level of the service file, also one that is not exported, has a struct or an enum with the same name at the top level of the route file. The two types agree ("Comparison of types"). An interface or an enum of a different kind than its backend type is not compared.
- Without a route file, the functions, the calls, and the types are not checked, because the absent route file is the error.
- An ignore comment does not stop the rule (`../../core/ignore-comment.md`). A cross rule does not run on a project that has only a frontend.

## `error-message-sync`

- It is a cross rule. It reads the string constants at the top level of `error_message.rs` directly in a src folder, and the string values of the enum `ErrorMessage` in `util/ajax/error-message.ts`. Each value of one list is in the other list. A constant that is not in the enum gives a diagnostic at the enum. Each of the two files that is absent gives a diagnostic at line 1 of `src/util/ajax/error-message.ts`, and then the values are not compared. When the frontend file has no enum `ErrorMessage`, each constant gives a diagnostic at line 1. An ignore comment does not stop it.

## `shared-type-sync`

- It is a cross rule. It reads each interface and each `enum` at the top level of `src/util/ajax/shared-type.ts`, and no other file. A type alias is not checked. When the file is absent, this rule does not run. `view-sync` checks the view files.
- The backend type is the struct with named fields, or the enum with only unit variants, that has the same name at the top level of a file in `src` of the backend. A type with no such backend type is an error. When more than one backend file has such a type with the name, it is an error at the type in `shared-type.ts`, and the type is not compared. Trade-off: two backend types of the same kind cannot have the name of a shared type.
- The two types agree ("Comparison of types").
- An `enum` can have the tag values of a backend enum with `tag`. Its name is the name of the backend enum and the name of the tag in `PascalCase`: `PaymentTermType` for the tag `type` of `PaymentTerm`. Its values agree with the variants of the backend enum. With a different name, it is an error, because the rule cannot find its backend enum.

## `view-sync`

- It is a cross rule. It compares the paths of the view files, and then the types in them. `shared-type-sync` compares the types in `shared-type.ts`.
- Each `.ts` file below `util/ajax/view` has a `.rs` file with the same path below `view` directly in a src folder, with `_` for each `-`, and each `.rs` file there has the `.ts` file. A `.rs` file with no `.ts` file gives a diagnostic at the folder `src/util/ajax/view`, also when the frontend does not have this folder. A file with a folder of the same name adjacent to it is a module file and is not checked. When the backend has no views, this rule does not run. A view file with a name in a wrong case, such as `client_view.ts`, is the pair of its view: `ajax-backend-sync` gives the error of its name.
- It compares each struct with named fields and each enum with only unit variants at the top level of a backend view, if the type has `derive(Serialize)`. The view file has an interface or an `enum` with the same name, and the two types agree ("Comparison of types"). An additional type in the view file is not an error.
- An ignore comment does not stop the rule.
