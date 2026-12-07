# DB: connection and migrations

The feature is `db`.

- PostgreSQL is the only supported database.
- `parse_url` accepts only `postgres://` and `postgresql://` and does not include the URL in the error.
- `Db::migrate_sqlx` runs a `sqlx` `Migrator`, so a project can keep its migrations as files and load them with `sqlx::migrate!`.
