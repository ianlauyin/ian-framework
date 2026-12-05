# Ajax tree and API router

Only the `project` ruleset runs these rules. The ajax tree is `util/ajax/api` directly in a src folder. The API router is `router/api` directly in a src folder.

- `ajax-tree` is a rule for the two sides. Each `.ts` file in the ajax tree has a handler file in a router tree.
- The handler file is a `.rs` file with the same path as the `.ts` file, or with the path of a folder that the `.ts` file is in. So one handler file can hold all the handlers of a feature.
- A file that has a folder with the same name adjacent to it is a module file and not a handler file.
- A handler file does not need an ajax file. A file below `util/ajax` that is not in the ajax tree is not checked. When no src folder has a router tree, the rule does not check.
- `router-folder`: A feature is one folder with its module file, or one file that holds all its handlers, so a file directly in the API router is not an error.
- `router-folder`: A folder with the name `public` or `protected` at any depth below the API router is an error. A feature folder can contain folders. The files in a feature folder are not checked. A `router` folder at a different place is not checked.
- `json-camel-case`: A router folder is a folder with the name `router` at any depth in the src folder. Each `async fn` at the top level of a file in a router folder is checked.
- `json-camel-case`: A type in `Json<...>` in a parameter is a request and needs `rename_all` `camelCase` for deserialize. A type in `Json<...>` in the return type is a response and needs it for serialize. `rename_all = "camelCase"` and `rename_all(serialize = ..., deserialize = ...)` are both read.
- `json-camel-case`: Generic arguments inside `Json` are checked, such as `Vec<Item>`. Only a struct or an enum in the same file is checked. An imported type and the fields of a type are not checked. A test file is not checked.
