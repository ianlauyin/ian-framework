# Ajax errors

- Status 0, 502, and 504 throw `NetworkConnectionException`, because a gateway or a proxy uses those statuses when the app is not reached.
- Status 503 throws `ApiError`, because the app uses 503 for a planned stop.
- The exception handler gets each ajax error that no code caught. An error that occurs while the handler runs is ignored, so the app shows one message at a time.
- A second `setupExceptionHandler` throws.
