# DB: errors

- Row-not-found and the PostgreSQL constraint codes `23505`, `23503`, `23502`, and `23514` become `DB_*` error codes without the SQL text or the bind values.
- The caller gives the message, which names the operation that failed.
- An I/O error, a TLS error, a pool timeout, or a closed pool is `DB_CONNECT_FAILED`, for a query also. `PostgresPool::connect` and `PostgresPool::connect_with` always give `DB_CONNECT_FAILED`.
- An encode error, a decode error, or a column error is `DB_INVALID_QUERY`, because PostgreSQL did not reject the statement.
