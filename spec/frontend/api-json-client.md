# API JSON client

`requestApiJson` sends a typed JSON request to the API.

- The first type parameter of `requestApiJson` is the URL. The caller gives the response type as the type of the target, so TypeScript infers the URL and checks the path parameters. A call that gives the request type and the response type as type arguments does not compile.
- A path parameter `.` or `..` is rejected, because encoding leaves those texts unchanged and the browser then changes the path.
- A query value that is `null` or `undefined` is not sent. An array sends one parameter for each item. A query value that is an object throws.
- A response text that is an ISO date and time becomes a `Date`.
