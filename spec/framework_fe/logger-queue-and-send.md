# Logger: queue and send

The browser logger sends events to the log route of `framework_rs`.

- `init` gets the mask patterns and the send interval. A second `init` throws.
- The default send interval is 60 seconds. An interval of less than 1 second throws, because the log route allows 10 requests each second from one IP address after the burst, and many browsers can share one IP address.
- One beacon holds a maximum of 60,000 bytes, because the browser refuses a larger beacon. A large queue goes in more than one beacon. An event that is larger than that limit is dropped.
- The queue holds a maximum of 1,000 events and drops the oldest event when it is full.
- The logger cannot read a beacon after the browser accepts it.
- An event `ts` is a UTC ISO text, because the log server and the log route convert it to HKT.
- `capture` takes a sync work or an async work and always gives a `Promise`, so the two have one call shape.
