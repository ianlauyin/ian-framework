# Rust public API layout

- The submodules of `logging`, `redis`, and `db` are private, so each item has one path, for example `db::<item>`.
- `AppError` is the shared error type. Its message and its `Debug` do not show the source, because the source can hold a secret.
