# DB: model

`#[derive(TableModel)]` is in the procedural macro crate `ian-framework-backend-derive`.

- The derive generates typed column constants directly on the model struct (`TableModel::column`), `FromRow`, and `TableModel`.
- The table name defaults to the snake_case struct name when `#[model(table = "...")]` is omitted.
- `#[model(generated)]` omits a column from inserts. `#[model(json)]` encodes and decodes a field as PostgreSQL JSON.
- `#[derive(TableModel)]` is exported only with the `db` feature.
