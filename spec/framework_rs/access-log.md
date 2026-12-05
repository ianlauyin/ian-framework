# Access log

- The access log writes `ip`, `user_agent`, and `request_url` after the handler fields, so a handler cannot replace those keys.
- The action is the route pattern, so one route gives one action. When no route matches, the action is the request path.
- When the request stops before the response, the access log records a warning.
- When the request has no client IP, the `ip` is `-`.
- `require_session` writes the `subject` of the session to the context of the access log, so a request of a session shows its subject.
