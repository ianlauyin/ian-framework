# DB: closed API

- Query builders stay internal, so projects cannot bypass the constrained API.
- `Db::pool` and `Tx::conn` are internal. `db` does not export `PgConnection`, `PgExecutor`, or the bound traits of the conditions and the assignments, so a project cannot name or implement them.
