# DB: transactions

- `PostgresTransaction` records an aborted flag when a statement fails on the transaction, other than `DB_NOT_FOUND` or `DB_INVALID_QUERY`.
- `PostgresTransaction::commit` rolls back and returns `DB_QUERY_FAILED` when that flag is set. Otherwise it sends `COMMIT` directly with no pre-check query.
