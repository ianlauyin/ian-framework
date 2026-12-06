# Logging: ship and flush

- Each tick of the ship loop sends chunks until the buffer is empty or a chunk fails.
- A flush stops after three failed batches, so a down log server does not keep the process open.
- A flush that leaves events writes one tracing error with the count of the events that remain, because that shipper cannot take another event.
- A ship failure does not put the request URL in the error source, because the URL can hold a query value.
