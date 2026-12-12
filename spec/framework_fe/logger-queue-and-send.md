# Logger: queue and send

The browser logger sends events to the log route of `framework_rs`.

- In a DEV build of Vite (`import.meta.env.DEV`), the logger does not send the events. It prints each event to the console with `console.info`, so a local server needs no log route. The rules below are for a production build.
- `init` gets the mask patterns and the send interval. A second `init` throws.
- The default send interval is 60 seconds. An interval of less than 1 second throws, because the log route allows 10 requests each second from one IP address after the burst, and many browsers can share one IP address.
- One beacon holds a maximum of 60,000 bytes, because the browser refuses a larger beacon. A large queue goes in more than one beacon. An event that is larger than that limit is dropped.
- The queue holds a maximum of 1,000 events and drops the oldest event when it is full.
- The timer sends with `fetch` and reads the status. After a network failure, status 429, or a status of 500 or more, the events go back to the front of the queue and go with the next send. A different status that is not ok drops the events, because the same request fails again.
- The timer takes the events out of the queue before it sends them, so a beacon does not send the same events while that send is in progress.
- When the page is hidden or goes away, the logger sends with a beacon, because the browser can stop a `fetch` of a page that goes away. The logger cannot read a beacon after the browser accepts it, so those events are not sent again.
- An event `ts` is a UTC ISO text, because the log server and the log route convert it to HKT.
- `capture` takes a sync work or an async work and always gives a `Promise`, so the two have one call shape.
