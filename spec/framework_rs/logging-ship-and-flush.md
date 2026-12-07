# Logging: ship and flush

- Each tick of the ship loop sends chunks until the buffer is empty or a chunk fails.
- The ship loop has a tick each 60 seconds. The push that makes the buffer hold one chunk (1,000 events) also starts a send, so the buffer does not fill between two ticks when the log server is up.
- After a chunk fails, the next send is at the next tick, so a down log server does not get a request for each event.
- A flush stops after three failed batches, so a down log server does not keep the process open.
- A flush that leaves events writes one tracing error with the count of the events that remain, because that shipper cannot take another event.
- A ship failure does not put the request URL in the error source, because the URL can hold a query value.
