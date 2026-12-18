# Request middleware

- When `Sec-Fetch-Site` is absent, the origin check compares `Origin` with `Host`, because a browser that does not send `Sec-Fetch-Site` still sends `Origin` on a POST.
- The cookie reader reads every `Cookie` field, because an HTTP/2 client can send each cookie in its own field.
- A bearer key compare uses the SHA-256 hashes, because slices of different lengths compare in less time.
- The RFC 9110 `token68` check lets a project reject an API key at startup.
