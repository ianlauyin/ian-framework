# App configuration

`#[derive(AppConfig)]` reads each field of a struct. `load_app_config` loads the config and reports the errors.

- Each field names its source with `#[config(env = "NAME")]` or `#[config(secret = "NAME")]`.
- A `String` field is required. An `Option<String>` field is optional, and it is `None` when the value is missing. A value is trimmed, and a blank value is missing.
- A `secret` field comes from Secret Manager first, and from the env variable of the same name when Secret Manager has no value or the process is not on Google Cloud. A `secret` field needs the `gcp` feature.
- The derive does not check the content of a value, so the code that uses the value refuses a bad URL.
- `load` reads all the fields before it returns, so one start shows all the config errors.
- `load_app_config` sends one `STARTUP/failed` event for each error directly and not through the buffer, because the process stops before the ship loop sends the buffer. With no logger, the events go to `tracing`. An event holds the message of the error and not its source.
- A project can use `load_app_config` without `serve_until_shutdown`.
- The error of an env read helper holds the name and does not hold the value, because the value can be a secret.
- `#[derive(AppConfig)]` is always built.
