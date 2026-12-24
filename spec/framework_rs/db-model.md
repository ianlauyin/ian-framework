# DB: model

`#[derive(Model)]` is in the procedural macro crate `ian-framework-rs-macros`, in the folder `framework_rs_macros`.

- The derive generates typed column constants directly on the model struct (`Model::column`), `FromRow`, and `Model`.
- The table name defaults to the snake_case struct name when `#[model(table = "...")]` is omitted.
- `#[model(generated)]` omits a column from inserts. `#[model(json)]` encodes and decodes a field as PostgreSQL JSON.
- `#[derive(Model)]` is exported only with the `db` feature.
