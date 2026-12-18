# Logging: events

- `record` writes an event to the logger. When no logger is set, `record` writes the event to `tracing`, so an event before the logger starts is not lost.
- `ServerLogger` accepts each `LogBatchSender`, so the log server can write its events to its database.
- An authorized POST is trusted, so the log server stores the `context` and the `extra` that the project sets.
- `log_operation` sets the latency after it builds the event, so the builder cannot replace the latency.
