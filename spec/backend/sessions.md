# Sessions

Cookie sessions are in Redis.

- A Redis key holds the hash of the token, so a copy of Redis does not give a working token. The subject set key is a hash of the subject, so the subject cannot change that key.
- The session TTL is the idle timeout, and each load starts it again. It is at most 400 days, because a browser caps a cookie lifetime at 400 days.
- A session also ends at the absolute TTL after its start, also when it is in use, because OWASP tells that each session has an idle timeout and an absolute timeout. The absolute TTL is not less than the session TTL.
- The Redis value holds the subject and the end time as JSON. A session that has no end time gets the absolute TTL at its first load, so no session is without a limit.
- `Session<T>` and `RedisSessionStore<T>` have a subject type `T`, and the default is `String`. The store keeps the `Display` text of the subject, and `load_and_refresh_session` parses it with `FromStr`.
- A stored subject that does not parse is removed and `load_and_refresh_session` returns no session, because the type of the subject changed and that session cannot be used.
- `require_session` puts `Session<T>` in the request, so a handler uses the same `T` as the store.
- The session cookie and the clear cookie use the same attributes, `HttpOnly`, `Secure`, `SameSite=Lax`, and `Path=/`, because a browser removes the cookie only when the attributes match.
- The subject set gets the session TTL each time a session of the subject starts or loads, in the same transaction as the expiry of the session. Thus the set does not expire before its sessions, and a subject that does not come back leaves no key.
- `create` runs as one script, so two sessions that start at the same time do not go above the session limit.
- `revoke_subject_sessions` runs as one script, so a session that starts at the same time is removed or is fully made after the removal.
- `load_and_refresh_session` and `remove` record each Redis command as a `RedisClient/{op}` event, so the commands of a session are in `redis_count` and `redis_ms` of the access log. Thus `require_session` adds 2 events to each request of a session.
- `RedisSessionStore::connection_manager` stays public for the tests of the session store.
