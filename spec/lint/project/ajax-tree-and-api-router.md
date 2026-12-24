# Ajax tree and API router

The ajax tree is `util/ajax/api` directly in a src folder. The API router is `router/api` directly in a src folder. A rule for the two sides is a cross rule of the project linter (`../linters-and-rule-lists.md`): the src folders are `src` of the frontend package and `src` of the backend crate.

- `ajax-tree` is a rule for the two sides. Each `.ts` file in the ajax tree has a handler file in a router tree.
- The handler file is a `.rs` file with the same path as the `.ts` file, or with the path of a folder that the `.ts` file is in. So one handler file can hold all the handlers of a feature.
- A file that has a folder with the same name adjacent to it is a module file and not a handler file.
- A handler file does not need an ajax file. A file below `util/ajax` that is not in the ajax tree is not checked. When no src folder has a router tree, the rule does not check.
- `router-folder` (`rs_structure` rule): A feature is one folder with its module file, or one file that holds all its handlers, so a file directly in the API router is not an error.
- `router-folder`: A folder with the name `public` or `protected` at any depth below the API router is an error. A feature folder can contain folders. The files in a feature folder are not checked. A `router` folder at a different place is not checked.
- `json-camel-case`: A router folder is a folder with the name `router` at any depth in the src folder. Each `async fn` at the top level of a file in a router folder is checked.
- `json-camel-case`: A type in `Json<...>` in a parameter is a request and needs `rename_all` `camelCase` for deserialize. A type in `Json<...>` in the return type is a response and needs it for serialize. `rename_all = "camelCase"` and `rename_all(serialize = ..., deserialize = ...)` are both read.
- `json-camel-case`: Generic arguments inside `Json` are checked, such as `Vec<Item>`. Only a struct or an enum in the same file is checked. An imported type and the fields of a type are not checked.
- The rules `ajax-handler`, `ajax-path`, and `ajax-type` are rules for the two sides. Each rule checks a service file against its handler file. The handler file is the file that `ajax-tree` finds. A service file with no handler file is not checked, because `ajax-tree` reports it.
- An ignore comment in the service file stops each of these three rules.
- `ajax-handler`: The name of an exported function declaration, without the path of the handler file at its start and `Ajax` at its end, is the name of an `async fn` at the top level of the handler file, in snake case. When no text remains, the handler has the name of the handler file.
- `ajax-handler`: A function with a different start or a different end is not checked, because `ajax-name` reports it.
- `ajax-path`: It checks each call of `ajax` and of `upload` in a service file. The first argument is a string literal. That text is the path literal of a `.route(...)` call in the handler file. `/api` at the start of the path of `upload` is removed first, because `upload` does not add it.
- `ajax-path`: The method of `ajax` is its second argument, and the method of `upload` is `POST`. The route has a `get`, `post`, `put`, `delete`, or `patch` call with that method in its second argument. A method that is not a string literal is not checked.
- `ajax-path`: The rule compares text. A route in a `nest` call has only a part of the path, so it does not agree.
- `ajax-type`: Each exported interface, type alias, and enum of a service file has a struct or an enum with the same name at the top level of the handler file. The fields are not compared.
- `ajax-view-tree`: It is a rule for the two sides. Each `.ts` file below `util/ajax/view` has a `.rs` file with the same path below `view` directly in a src folder, and each `.rs` file there has the `.ts` file. A file with a folder of the same name adjacent to it is a module file and is not checked. When one of the two folders does not exist, the rule does not check.
- `error-message-sync`: It is a rule for the two sides. It reads the string constants at the top level of `error_message.rs` directly in a src folder, and the string values of the enum `ErrorMessage` in `util/ajax/error-message.ts`. Each value of one list is in the other list. When one of the two is absent, the rule does not check. An ignore comment stops it.
- `json-camel-case` also checks a type that the handler file imports with a `use` that starts with `crate`. The type is in the file of that module path, or in its `mod.rs`. The diagnostic is at the type, one time for a request and one time for a response, and an ignore comment at the type stops it. This part is an `rs_structure` rule with the same rule id.
