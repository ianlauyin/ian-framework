# Redis: connection

The feature is `redis`.

- The caller gives the `ConnectionManagerConfig`, so the project sets the timeouts and the retries.
- `Redis::connect` and `Redis::connect_with` open the connection before they return, so a Redis that is down fails at startup. They send no `PING`, because the `redis` crate sends its setup commands on the new connection.
- `Redis::conn` is internal. A project that needs a command that `script` cannot do makes its `ConnectionManager` and gives a clone to `Redis::from_manager`.
