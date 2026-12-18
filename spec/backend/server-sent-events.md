# Server-sent events

`sse_from_broadcast_receiver` sends the messages of a broadcast channel. The feature is `sse`.

- Each message is one JSON event. A message that cannot become JSON is skipped.
- A receiver that lags skips the lost messages and sends the next message. The client gets no sign of the lost messages.
- The stream ends at shutdown, so an open stream does not stop the graceful shutdown. The stream also ends when all senders close.
