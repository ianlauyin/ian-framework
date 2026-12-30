# Server start and shutdown

- The project makes the logger, the stores, the routers, the listeners, and the `ShutdownReceiver`, and it starts its jobs.
- `run` gets the listeners, so the project binds the addresses and a test can use port 0.
- `run` gives the socket peer address to each request as `ConnectInfo<SocketAddr>`. Behind a proxy, this is the address of the proxy.
- `run` starts the log ship loop only when a logger is set.
- When one server stops, `run` triggers the shutdown, so the other servers stop too. `run` returns after the last server stops and after the final flush of the logs.
- The `STARTUP/listening` event holds all the addresses in one `addr` value with commas between them.
- A server that stops with an error records a `SERVER/stopped` error event with the code `SERVER_STOPPED`, and `run` returns exit code 1. The event goes through the buffer, because the final flush sends it. The event does not hold the text of the I/O error.
- `ShutdownReceiver::wait` returns a `'static` future that owns its receiver, so the caller does not borrow `ShutdownReceiver`.
- The first trigger records `SHUTDOWN/started` before it notifies the waiters, so the log shipper can send the event in its final flush.
