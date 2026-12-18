# DB public API boundary

- Query builders stay internal, so projects cannot bypass the constrained API.
- `PostgresPool::pool` and `PostgresTransaction::conn` are internal. `db` does not export `PgConnection`, `PgExecutor`, or the bound traits of the conditions and the assignments, so a project cannot name or implement them.
