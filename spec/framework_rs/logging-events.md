# Logging: events

- `record` writes an event to the logger. When no logger is set, `record` writes the event to `tracing`, so an event before the logger starts is not lost.
- `Logger` accepts each `LogShipper`, so the log server can write its events to its database.
- An authorized POST is trusted, so the log server stores the `context` and the `extra` that the project sets.
- `with_log` sets the latency after it builds the event, so the builder cannot replace the latency.
