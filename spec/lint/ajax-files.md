# Ajax files

Only the `project` ruleset runs these rules. An ajax file is a file below `util/ajax` in the src folder.

- `ajax-name`: The name comes from the path after `util/ajax`, without a first `api`. An access tier folder is a part of the name. A `/`, a `-`, and a `_` each start a new word.
- `ajax-name`: Each exported function declaration has the name `{name}Ajax`. A file with no exported function declaration is an error.
- `ajax-name`: A type is an interface or a type alias with a name that ends with `Request` or `Response`. Only a type and a different type can be between a type and the function after it. A declaration with a different name is not checked. `shared-types.ts` directly in `util/ajax` is not checked.
- `ajax-no-extends`: Each class with `extends` and each interface with `extends` is an error. A test file is checked.
