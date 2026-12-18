# Redis: commands

- Projects use `redis::get!`, `redis::set!`, `redis::delete!`, `redis::add!`, `redis::remove!`, `redis::members!`, and `redis::contains!` with a `&RedisClient` as the first argument.
- Each command is a macro, so all commands have the same call form, and `set!` accepts the optional `ttl =` argument. `RedisClient` has no command method, so each command has one form.
- At the crate root each macro has the `redis_` prefix, for example `redis_set`, and `redis` exports it again without the prefix.
- `set!` replaces the old value. Its `ttl` argument goes to Redis in milliseconds.
- `get` returns `None` for a key that is not there. `delete` returns `false` when the key was not there.
- Each value is stored as JSON, so one format holds a string, a list, a struct, and an enum. Thus a string value has quotation marks in Redis, and a value that a different program wrote must be JSON.
- `add`, `remove`, `members`, and `contains` work on a Redis set. `set!` does not make a Redis set. A member is also JSON, and two members are equal when their JSON bytes are equal. A Redis set has no TTL argument, and `delete` removes it.
