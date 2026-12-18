# API service files

A service file is a file below `api/services` in the src folder.

- `api-service-function-name` checks only a file below `api/services`. A file in `api/views` and `util/requestApiJson/shared-type.ts` are not checked.
- `api-service-function-name`: A file below `api/services` is a service file. It has the request functions of one handler file, and the request and response types of these functions.
- `api-service-function-name`: The name comes from the path after `api/services`. An access tier folder is a part of the name. A `/`, a `-`, and a `_` each start a new word.
- `api-service-function-name`: Each exported function declaration has the name `{name}{handler}Request`. The handler part starts a new word, and it can be empty. A file with no exported function declaration is an error.
- `api-service-function-name` does not check the name or the place of a type.
- `api-types-no-inheritance`: Each class with `extends` and each interface with `extends` is an error. A test file is checked.
- `api-service-import-scope`: Only `module/{module}/index.ts` can import a value from a file below `api/services`. Each other file can import only a type: `import type {A}`, or `import {type A, type B}`. An import with `type` only on some names is a value import.
- `api-service-import-scope`: An `import`, a re-export with `from`, and an `import()` are each checked. An alias path and a relative path are each checked. A test file is not checked.
- `api-client-import-location`: Only the `application` ruleset runs it. A value import of `requestApiJson` or `uploadMultipartFile` from `ian-framework-frontend` is an error in each file that is not below `api/services`. A type import, an import of a different name, and a test file are not errors. A re-export and a namespace import are not checked.
- `no-direct-browser-http-or-storage`: Only the `application` ruleset runs it. `fetch`, `XMLHttpRequest`, `localStorage`, and `sessionStorage` are errors when the file does not declare the name, also as a property of `window`, `globalThis`, or `self`. A `sendBeacon` property of each object is an error. The fix is `requestApiJson`, `uploadMultipartFile`, `downloadFile`, or `createJsonWebStorage` of `ian-framework-frontend`.
- `no-direct-browser-http-or-storage`: A name of a type, a name that the file declares or imports, a property of a different object, and a test file are not errors.
