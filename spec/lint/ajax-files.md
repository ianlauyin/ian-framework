# Ajax files

An ajax file is a file below `util/ajax` in the src folder.

- `ajax-name` checks only a file below `util/ajax/api`. A file in `util/ajax/view` and `util/ajax/shared-type.ts` are not checked.
- `ajax-name`: A file below `util/ajax/api` is a service file. It has the ajax functions of one handler file, and the request and response types of these functions.
- `ajax-name`: The name comes from the path after `util/ajax/api`. An access tier folder is a part of the name. A `/`, a `-`, and a `_` each start a new word.
- `ajax-name`: Each exported function declaration has the name `{name}{handler}Ajax`. The handler part starts a new word, and it can be empty. A file with no exported function declaration is an error.
- `ajax-name` does not check the name or the place of a type.
- `ajax-no-extends`: Each class with `extends` and each interface with `extends` is an error. A test file is checked.
- `ajax-import`: Only `module/{module}/index.ts` can import a value from a file below `util/ajax/api`. Each other file can import only a type: `import type {A}`, or `import {type A, type B}`. An import with `type` only on some names is a value import.
- `ajax-import`: An `import`, a re-export with `from`, and an `import()` are each checked. An alias path and a relative path are each checked. A test file is not checked.
- `ajax-call-place`: Only the `project` ruleset runs it. A value import of `ajax` or `upload` from `ian-framework-fe` is an error in each file that is not below `util/ajax/api`. A type import, an import of a different name, and a test file are not errors. A re-export and a namespace import are not checked.
- `no-browser-io`: Only the `project` ruleset runs it. `fetch`, `XMLHttpRequest`, `localStorage`, and `sessionStorage` are errors when the file does not declare the name, also as a property of `window`, `globalThis`, or `self`. A `sendBeacon` property of each object is an error. The fix is `ajax`, `upload`, `downloadFile`, or `createStorage` of `ian-framework-fe`.
- `no-browser-io`: A name of a type, a name that the file declares or imports, a property of a different object, and a test file are not errors.
