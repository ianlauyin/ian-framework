# Logging: operation events

`request_scope` links the `db` and `redis` operations to the active HTTP request.

- Each operation writes its own event with its latency, so each call is recorded.
- The action is `DB/{op}` or `Redis/{op}`, for example `DB/select_one`, `DB/sql`, `DB/begin`, `DB/commit`, `DB/rollback`, `DB/connect`, `DB/migrate`, `Redis/get`, and `Redis/script`. A model operation puts its table in `extra`.
- A failure is `error`. A slow success is `warn`. A fast success is `info`.
- The slow limit of `db` is 500 ms, because 500 ms is a usual limit for a slow PostgreSQL query. The limit is a constant, so a slow migration or a slow connection also gives `warn`.
- The slow limit of `redis` is 100 ms, because a Redis command usually takes less than 1 ms.
- An event does not hold the SQL text, the bind values, the Redis key, or the Redis value, because they can hold user data.
- The access log sets a request scope with its event ID. A job run does the same with the ID of its job event. See `jobs.md`. Inside a request, the event has `request_id`, and the operation adds to the `db_count`, `db_ms`, `redis_count`, and `redis_ms` totals of the access log event.
- Inside a request, a failure holds the error code only, because the access log event holds the full exception. Outside a request, a failure writes the full exception.
