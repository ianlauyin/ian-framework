# Spec

A spec file holds only the key design decisions, the behaviour, and the requirements. Read the code for the implementation details. When you change the code or the design, update the spec in the same change.

Put a rule in one file only. When a rule applies to more than one feature, put it in the shared file and refer to that file.

## framework_fe

| File | Scope |
|---|---|
| `spec/framework_fe/ajax-client.md` | `ajax`: the typed JSON request, the path and query parameters, and the date parse of the response |
| `spec/framework_fe/ajax-errors.md` | The ajax error types by status, and `setupExceptionHandler` for the errors that no code caught |
| `spec/framework_fe/error-boundary.md` | `ErrorBoundary`, the error boundary of the app |
| `spec/framework_fe/file-upload-and-file-download.md` | `upload` and `downloadFile` |
| `spec/framework_fe/locale-and-theme.md` | `createLocale` and `createTheme` |
| `spec/framework_fe/logger-errors.md` | The browser logger: the error events, the stack, and `Logger.capture` |
| `spec/framework_fe/logger-navigation.md` | The browser logger: `trackNavigation` and the page URL in the context |
| `spec/framework_fe/logger-queue-and-send.md` | The browser logger: `init`, the queue, the send interval, and the beacon size |
| `spec/framework_fe/module.md` | `Module`, `registerModule`, `ModuleMap`, and `moduleState` |
| `spec/framework_fe/page-context.md` | `PageContext`, `registerPage`, `provide`, and `action` |
| `spec/framework_fe/page-hooks.md` | The page hooks `onEnter`, `onLeave`, and `onTick` |
| `spec/framework_fe/page-loading-flag.md` | The page `loading` flag and `withLoading` |
| `spec/framework_fe/page-loading.md` | `async` (the lazy page) and `AsyncContent` (the suspense boundary of the page outlet) |
| `spec/framework_fe/router.md` | `KeyedRouter` and the keyed route groups |
| `spec/framework_fe/utilities.md` | Typed storage, `sleep`, and `hktIsoString` |
| `spec/framework_fe/version-check.md` | The check for a new version of the app, and `reload` |

## framework_rs

| File | Scope |
|---|---|
| `spec/framework_rs/access-log.md` | The access log of each request |
| `spec/framework_rs/browser-log-route.md` | `POST /log`, the route for the events of the browser logger |
| `spec/framework_rs/client-ip-allowed-ip-list-and-rate-limit.md` | The client IP, the allowed IP list, and the rate limit |
| `spec/framework_rs/config.md` | `#[derive(Config)]` and `load_config` |
| `spec/framework_rs/db-closed-api.md` | DB: the internal items that a project cannot use |
| `spec/framework_rs/db-connection-and-migrations.md` | DB: the feature `db`, the connection, and the migrations |
| `spec/framework_rs/db-errors.md` | DB: the `DB_*` error codes |
| `spec/framework_rs/db-model.md` | DB: `#[derive(Model)]` |
| `spec/framework_rs/db-operations.md` | DB: the operation macros, the conditions, and the assignments |
| `spec/framework_rs/db-results-and-returns.md` | DB: the result of each operation, and the `returns` argument |
| `spec/framework_rs/db-source-layout.md` | DB: the files and the folders of the `db` source |
| `spec/framework_rs/db-transactions.md` | DB: `Tx`, the aborted flag, and `commit` |
| `spec/framework_rs/google-cloud-and-secret-manager.md` | Google Cloud credentials, `GOOGLE_CLOUD_PROJECT`, and Secret Manager |
| `spec/framework_rs/google-cloud-storage.md` | Google Cloud Storage: the connection, the signed URL, and the object metadata |
| `spec/framework_rs/logging-events.md` | Logging: `record`, `Logger`, `LogShipper`, and `with_log` |
| `spec/framework_rs/logging-mask.md` | Logging: the mask patterns |
| `spec/framework_rs/logging-operation-events.md` | Logging: `request_scope` and the events of the `db` and `redis` operations |
| `spec/framework_rs/logging-ship-and-flush.md` | Logging: the ship loop and the flush |
| `spec/framework_rs/module-api.md` | The public module paths and `Exception` |
| `spec/framework_rs/monitors.md` | The CPU monitor and the disk monitor |
| `spec/framework_rs/password-hashes.md` | The password hash and `verify_password` |
| `spec/framework_rs/redis-commands.md` | Redis: the command macros and the JSON values |
| `spec/framework_rs/redis-connection.md` | Redis: the feature `redis` and the connection |
| `spec/framework_rs/redis-errors.md` | Redis: the `REDIS_*` error codes |
| `spec/framework_rs/redis-script.md` | Redis: `script`, the Lua script |
| `spec/framework_rs/request-checks.md` | The origin check, the cookie reader, and the bearer key check |
| `spec/framework_rs/routes.md` | The version route, the health route, and the SPA route |
| `spec/framework_rs/server-sent-events.md` | `broadcast_sse` and the feature `sse` |
| `spec/framework_rs/server-start-and-shutdown.md` | `run`, the server start, and the graceful shutdown |
| `spec/framework_rs/sessions.md` | The cookie sessions in Redis, the TTLs, and `SessionStore` |
| `spec/framework_rs/time.md` | Hong Kong time `hkt_now` and `hkt_today`, and `Quarter` |

## lint

| File | Scope |
|---|---|
| `spec/lint/ajax-files.md` | `ajax-name` and the ajax files below `util/ajax` |
| `spec/lint/ajax-tree-and-api-router.md` | `ajax-tree` and `router-folder`: the ajax tree and the API router |
| `spec/lint/biome-and-stylelint.md` | How `ian-lint` runs Biome and Stylelint |
| `spec/lint/checked-files.md` | The files that the linter checks, the file tree, and the read errors |
| `spec/lint/class-and-declaration-order.md` | `declaration-order`, `override-method-order`, and `private-method-order` |
| `spec/lint/comments.md` | `no-comment` and `no-comment-ignore` |
| `spec/lint/components.md` | `component-folder` and the component props |
| `spec/lint/configuration-and-rulesets.md` | `lint.config.json`, the `framework` and `project` rulesets, and the rule lists |
| `spec/lint/css-parser.md` | The CSS parser and the selector data |
| `spec/lint/css-rules.md` | `nested-selector`, `single-root-selector`, `global-prefix`, and `page-css` |
| `spec/lint/file-place-and-test-files.md` | The place of a file, the test files, the test items, and `file-name` |
| `spec/lint/ignore-comment.md` | `ian-lint-ignore`, the comment that stops a rule on one line |
| `spec/lint/modules.md` | `module-shape` and `module-registration` |
| `spec/lint/pages.md` | `page-context` and `page-import` |
| `spec/lint/program.md` | The `ian-lint` program, its arguments, and the diagnostic output |
| `spec/lint/rust-env-and-config.md` | `env-name`, `std-env`, and `config-import` |
| `spec/lint/rust-errors.md` | `result-type`, `exception-code`, and `no-panic` |
| `spec/lint/rust-imports.md` | `import-order`, `no-framework-alias`, `ops-import`, and `single-import` |
| `spec/lint/rust-items.md` | `impl-order`, `inherent-impl`, `private-static`, and `cfg-on-mod` |
| `spec/lint/rust-macro-calls.md` | How the linter reads the code in a macro call |
| `spec/lint/source-layout.md` | The source layout of the rules |
| `spec/lint/tests.md` | `test-path` and `test-mod` |
| `spec/lint/typescript-declarations.md` | How the linter reads the imports and the constants, and `no-top-level-arrow` |
| `spec/lint/typescript-import-paths.md` | The import paths that `module-import` and `page-import` check |
