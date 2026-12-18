use sqlx::PgPool;
use sqlx::migrate::Migrator;
use sqlx::postgres::PgConnectOptions;
use sqlx::postgres::PgPoolOptions;

use super::error::DB_CONNECT_FAILED;
use super::error::DB_MIGRATION_FAILED;
use super::error::DB_URL_INVALID;
use super::error::to_exception;
use super::queries::log_db_query;
use super::transaction::PostgresTransaction;
use crate::app_error;
use crate::app_error::AppError;

#[derive(Clone)]
pub struct PostgresPool {
    pool: PgPool,
}

impl PostgresPool {
    pub async fn connect(url: &str, options: PgPoolOptions) -> Result<Self, AppError> {
        let connect_options = parse_postgres_url(url)?;
        Self::connect_with_pg_options(connect_options, options).await
    }

    pub async fn connect_with_pg_options(
        connect_options: PgConnectOptions,
        pool_options: PgPoolOptions,
    ) -> Result<Self, AppError> {
        log_db_query("DB/connect", None, async {
            let pool = pool_options
                .connect_with(connect_options)
                .await
                .map_err(|err| {
                    app_error!(
                        code = DB_CONNECT_FAILED,
                        "cannot connect to postgresql",
                        source = err
                    )
                })?;
            Ok(Self { pool })
        })
        .await
    }

    pub const fn from_pool(pool: PgPool) -> Self {
        Self { pool }
    }

    pub(crate) const fn pool(&self) -> &PgPool {
        &self.pool
    }

    pub async fn begin(&self) -> Result<PostgresTransaction<'_>, AppError> {
        log_db_query("DB/begin", None, async {
            let inner = self
                .pool
                .begin()
                .await
                .map_err(|err| to_exception("begin transaction failed", err))?;
            Ok(PostgresTransaction::new(inner))
        })
        .await
    }

    pub async fn transaction<F, T>(&self, work: F) -> Result<T, AppError>
    where
        F: AsyncFnOnce(&mut PostgresTransaction<'_>) -> Result<T, AppError>,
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

    pub async fn run_migrations(&self, migrator: &Migrator) -> Result<(), AppError> {
        log_db_query("DB/migrate", None, async {
            migrator.run(&self.pool).await.map_err(|err| {
                app_error!(
                    code = DB_MIGRATION_FAILED,
                    "database migration failed",
                    source = err
                )
            })
        })
        .await
    }

    pub async fn close(&self) {
        self.pool.close().await;
    }
}

pub fn parse_postgres_url(url: &str) -> Result<PgConnectOptions, AppError> {
    if !url.starts_with("postgres://") && !url.starts_with("postgresql://") {
        return Err(app_error!(
            code = DB_URL_INVALID,
            "postgresql url is not valid"
        ));
    }
    url.parse()
        .map_err(|_err| app_error!(code = DB_URL_INVALID, "postgresql url is not valid"))
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn parse_url_accepts_postgres_schemes() {
        parse_postgres_url("postgres://user:pass@localhost:5432/app").unwrap();
        parse_postgres_url("postgresql://user:pass@localhost:5432/app?sslmode=require").unwrap();
    }

    #[test]
    fn parse_url_rejects_other_schemes_without_leaking_url() {
        let err =
            parse_postgres_url("mysql://secret_user:secret_pass@localhost:3306/app").unwrap_err();
        assert_eq!(err.code(), DB_URL_INVALID);
        assert!(!err.message().contains("secret_pass"));
        assert!(!err.message().contains("mysql"));
    }
}
