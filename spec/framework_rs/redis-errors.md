# Redis: errors

- A value that cannot become JSON, or JSON that cannot become the requested type, is `REDIS_VALUE_INVALID`.
- A client configuration error is `REDIS_URL_INVALID`.
- An I/O error, a timeout, a dropped connection, or a refused connection is `REDIS_UNREACHABLE`, for a command and a script also.
- Each other error is `REDIS_COMMAND_FAILED`, and a script that fails also.
