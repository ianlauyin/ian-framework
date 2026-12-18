# Logger: errors

- A failed script, style, or image load does not bubble, so the listener uses the capture phase.
- An event of an `Error` has the name in `errorName` and the stack in `stack`. The log route puts them in the error message.
- The name `Error` is not sent. The first line of the stack is not sent when it is the name and the message.
- The stack is masked and has a maximum of 4,096 characters, because the log route keeps that number.
- The message of a thrown value that is not an `Error` is the text of that value. That event has no stack, because that stack shows the logger and not the cause.
- `BrowserLogger.logOperation` records a failed work as an `error` event. It records a `warn` event when the error is an `HttpStatusError` with a status from 400 to 499, because a client error is not a fault of the app.
