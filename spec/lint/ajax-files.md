# Ajax files

Only the `project` ruleset runs these rules. An ajax file is a file below `util/ajax` in the src folder.

- `ajax-name` checks only a file below `util/ajax/api`. A file in `util/ajax/view` and `util/ajax/shared-type.ts` are not checked.
- `ajax-name`: A file below `util/ajax/api` is a service file. It has the ajax functions of one handler file, and the request and response types of these functions.
- `ajax-name`: The name comes from the path after `util/ajax/api`. An access tier folder is a part of the name. A `/`, a `-`, and a `_` each start a new word.
- `ajax-name`: Each exported function declaration has the name `{name}{handler}Ajax`. The handler part starts a new word, and it can be empty. A file with no exported function declaration is an error.
- `ajax-name` does not check the name or the place of a type.
- `ajax-no-extends`: Each class with `extends` and each interface with `extends` is an error. A test file is checked.
