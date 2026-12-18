# Redis: script

- `redis_script` runs a Lua script. It sends its keys and its arguments as the native types of Redis and not as JSON, because Lua compares and calculates with the plain text. Its result is also a native type.
- `redis` does not export the bound traits of those types, so a project cannot name or implement them.
