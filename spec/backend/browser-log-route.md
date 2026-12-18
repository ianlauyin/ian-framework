# Browser log route

`POST /log` gets the events of the browser logger.

- The route sends the events to the log shipper before it gives the response, so the browser can send the events again after a failure. When no logger is set, the route writes the events to `tracing`.
- The route allows a burst of 300 requests and then 10 requests each second from one IP address, because the route has no authentication and many browsers can share one IP address.
- A browser event can have `errorName` and `stack`. The route puts the name before the error message and the stack after it, so the log server needs no new field. An event that has no error message does not keep the name or the stack.
