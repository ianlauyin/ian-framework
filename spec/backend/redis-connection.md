# Redis: connection

The feature is `redis`.

- The caller gives the `ConnectionManagerConfig`, so the project sets the timeouts and the retries.
- `RedisClient::connect` and `RedisClient::connect_with` open the connection before they return, so a Redis that is down fails at startup. They send no `PING`, because the `redis` crate sends its setup commands on the new connection.
- `RedisClient::conn` is internal. A project that needs a command that `redis_script` cannot do makes its `ConnectionManager` and gives a clone to `RedisClient::from_manager`.
