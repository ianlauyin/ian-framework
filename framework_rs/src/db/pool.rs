use sqlx::PgPool;
use sqlx::migrate::Migrator;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

use super::error::{DB_URL_INVALID, map_connect_error, map_query_error};
use super::migration::{Migration, run_migrations, run_sqlx_migrations};
use super::tx::Tx;
use crate::exception;
use crate::exception::Exception;

#[derive(Clone)]
pub struct Db {
    pool: PgPool,
}

impl Db {
    pub async fn connect(url: &str, options: PgPoolOptions) -> Result<Self, Exception> {
        let connect_options = parse_url(url)?;
        Self::connect_with(connect_options, options).await
    }

    pub async fn connect_with(
        connect_options: PgConnectOptions,
        pool_options: PgPoolOptions,
    ) -> Result<Self, Exception> {
        let pool = pool_options
            .connect_with(connect_options)
            .await
            .map_err(map_connect_error)?;
        Ok(Self { pool })
    }

    pub const fn from_pool(pool: PgPool) -> Self {
        Self { pool }
    }

    pub(crate) const fn pool(&self) -> &PgPool {
        &self.pool
    }

    pub async fn ping(&self) -> Result<(), Exception> {
        let _: i32 = sqlx::query_scalar("SELECT 1")
            .fetch_one(&self.pool)
            .await
            .map_err(map_connect_error)?;
        Ok(())
    }

    pub async fn begin(&self) -> Result<Tx<'_>, Exception> {
        let inner = self.pool.begin().await.map_err(map_query_error)?;
        Ok(Tx::new(inner))
    }

    pub async fn transaction<F, T>(&self, work: F) -> Result<T, Exception>
    where
        F: AsyncFnOnce(&mut Tx<'_>) -> Result<T, Exception>,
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

    pub async fn migrate(&self, migrations: &[Migration]) -> Result<(), Exception> {
        run_migrations(&self.pool, migrations).await
    }

    pub async fn migrate_sqlx(&self, migrator: &Migrator) -> Result<(), Exception> {
        run_sqlx_migrations(&self.pool, migrator).await
    }

    pub async fn close(&self) {
        self.pool.close().await;
    }
}

pub fn parse_url(url: &str) -> Result<PgConnectOptions, Exception> {
    if !url.starts_with("postgres://") && !url.starts_with("postgresql://") {
        return Err(exception!(
            code = DB_URL_INVALID,
            "postgresql url is not valid"
        ));
    }
    url.parse()
        .map_err(|_err| exception!(code = DB_URL_INVALID, "postgresql url is not valid"))
}
