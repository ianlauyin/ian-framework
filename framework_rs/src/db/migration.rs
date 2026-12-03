use std::error::Error;

use sqlx::PgPool;
use sqlx::migrate::Migrator;

use super::error::DB_MIGRATION_FAILED;
use crate::exception;
use crate::exception::Exception;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Migration {
    pub version: i64,
    pub name: &'static str,
    pub sql: &'static str,
}

impl Migration {
    pub const fn new(version: i64, name: &'static str, sql: &'static str) -> Self {
        Self { version, name, sql }
    }
}

pub(crate) async fn run_migrations(
    pool: &PgPool,
    migrations: &[Migration],
) -> Result<(), Exception> {
    let mut ordered: Vec<Migration> = migrations.to_vec();
    ordered.sort_by_key(|migration| migration.version);
    if ordered
        .windows(2)
        .any(|pair| matches!(pair, [a, b] if a.version == b.version))
    {
        return Err(exception!(
            code = DB_MIGRATION_FAILED,
            "duplicate migration version"
        ));
    }

    sqlx::raw_sql(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version BIGINT PRIMARY KEY,
            name TEXT NOT NULL,
            applied_at TIMESTAMPTZ NOT NULL DEFAULT now()
        )",
    )
    .execute(pool)
    .await
    .map_err(migration_failed)?;

    let applied: Vec<i64> =
        sqlx::query_scalar("SELECT version FROM schema_migrations ORDER BY version")
            .fetch_all(pool)
            .await
            .map_err(migration_failed)?;

    for migration in ordered {
        if applied.binary_search(&migration.version).is_ok() {
            continue;
        }
        let mut tx = pool.begin().await.map_err(migration_failed)?;
        sqlx::raw_sql(migration.sql)
            .execute(&mut *tx)
            .await
            .map_err(migration_failed)?;
        sqlx::query("INSERT INTO schema_migrations (version, name) VALUES ($1, $2)")
            .bind(migration.version)
            .bind(migration.name)
            .execute(&mut *tx)
            .await
            .map_err(migration_failed)?;
        tx.commit().await.map_err(migration_failed)?;
    }

    Ok(())
}

pub(crate) async fn run_sqlx_migrations(
    pool: &PgPool,
    migrator: &Migrator,
) -> Result<(), Exception> {
    migrator.run(pool).await.map_err(migration_failed)
}

fn migration_failed(err: impl Error + Send + Sync + 'static) -> Exception {
    exception!(
        code = DB_MIGRATION_FAILED,
        "database migration failed",
        source = err
    )
}
