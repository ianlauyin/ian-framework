# Client IP, allowed IP list, and rate limit

- The client IP is the `CF-Connecting-IP` header only, so the server must accept traffic only from Cloudflare. A client that can reach the server directly can set the IP for the allowed IP list, the rate limit, and the access log.
- The allowed IP list accepts an address or a CIDR range. It refuses a range with host bits set, because such a range is usually a typo.
- An IPv4-mapped IPv6 address does not match an IPv4 range.
- A full rate-limit map drops a batch of the least recently used buckets at one time, so a full scan is rare.
- The `on_reject` function is `Send` and `Sync`, so two calls can run at the same time.
