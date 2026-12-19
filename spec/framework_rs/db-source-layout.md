# DB: source layout

- `src/db.rs` has only the module list and the exports. A project reads this file to see the public API.
- The `db` folder has one folder for each subject:

| Path | Content |
|---|---|
| `connection/` | `pool.rs` (the `Db` pool and the migrations), `tx.rs` (the transaction), `executor.rs` (what an operation can run on) |
| `model.rs` | The `Model` trait that `#[derive(Model)]` writes |
| `expr/` | The parts of a statement that a project gives: `column.rs`, `condition.rs`, `assignment.rs`, `order.rs`, and `value.rs` (the values that a column accepts) |
| `query/` | The parts that build and run SQL: `builder.rs`, `returning.rs` (the `returns` lists), `raw.rs` (`db::sql!`) |
| `ops/` | One file for each operation: `select.rs`, `insert.rs`, `update.rs`, `delete.rs`. `ops.rs` has the log and the SQL parts that the operations share. |
| `error.rs` | The error codes and the change from a database error to an exception |

- A macro is in the file of its function. Thus `ops/insert.rs` has `insert!` and `insert_batch!` with the functions that they call, and `query/returning.rs` has the macro that reads a `returns` list. There is no `macros` folder.
- `ops/insert/build.rs` has the SQL builders of the insert, because the insert has more SQL forms than the other operations.
- The code in `db` refers to a different `db` file with the full path from `crate::db`. A subject folder has no re-export, so each name has one path.
