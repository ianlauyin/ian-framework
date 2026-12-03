use sqlx::PgPool;
use sqlx::migrate::Migrator;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

use super::error::{DB_URL_INVALID, DbError, map_connect_error, map_query_error};
use super::migration::{Migration, run_migrations, run_sqlx_migrations};
use super::tx::Tx;
use crate::exception;

#[derive(Clone)]
pub struct Db {
    pool: PgPool,
}

impl Db {
    pub async fn connect(url: &str, options: PgPoolOptions) -> Result<Self, DbError> {
        let connect_options = parse_url(url)?;
        Self::connect_with(connect_options, options).await
    }

    pub async fn connect_with(
        connect_options: PgConnectOptions,
        pool_options: PgPoolOptions,
    ) -> Result<Self, DbError> {
        let pool = pool_options
            .connect_with(connect_options)
            .await
            .map_err(map_connect_error)?;
        Ok(Self { pool })
    }

    pub const fn from_pool(pool: PgPool) -> Self {
        Self { pool }
    }

    pub const fn pool(&self) -> &PgPool {
        &self.pool
    }

    pub async fn ping(&self) -> Result<(), DbError> {
        let _: i32 = sqlx::query_scalar("SELECT 1")
            .fetch_one(&self.pool)
            .await
            .map_err(map_connect_error)?;
        Ok(())
    }

    pub async fn begin(&self) -> Result<Tx<'_>, DbError> {
        let inner = self.pool.begin().await.map_err(map_query_error)?;
        Ok(Tx::new(inner))
    }

    pub async fn transaction<F, T, E>(&self, work: F) -> Result<T, E>
    where
        F: AsyncFnOnce(&mut Tx<'_>) -> Result<T, E>,
        E: From<DbError>,
    {
        let mut tx = self.begin().await?;
        match work(&mut tx).await {
            Ok(value) => {
                tx.commit().await?;
                Ok(value)
            }
            Err(err) => {
                let _ = tx.rollback().await;
                Err(err)
            }
        }
    }

    pub async fn migrate(&self, migrations: &[Migration]) -> Result<(), DbError> {
        run_migrations(&self.pool, migrations).await
    }

    pub async fn migrate_sqlx(&self, migrator: &Migrator) -> Result<(), DbError> {
        run_sqlx_migrations(&self.pool, migrator).await
    }

    pub async fn close(&self) {
        self.pool.close().await;
    }
}

pub fn parse_url(url: &str) -> Result<PgConnectOptions, DbError> {
    if !url.starts_with("postgres://") && !url.starts_with("postgresql://") {
        return Err(DbError::new(exception!(
            code = DB_URL_INVALID,
            "postgresql url is not valid"
        )));
    }
    url.parse().map_err(|_err| {
        DbError::new(exception!(
            code = DB_URL_INVALID,
            "postgresql url is not valid"
        ))
    })
}
