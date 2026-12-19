use sqlx::PgPool;
use sqlx::migrate::Migrator;
use sqlx::postgres::PgConnectOptions;
use sqlx::postgres::PgPoolOptions;

use crate::db::connection::tx::Tx;
use crate::db::error::DB_CONNECT_FAILED;
use crate::db::error::DB_MIGRATION_FAILED;
use crate::db::error::DB_URL_INVALID;
use crate::db::error::to_exception;
use crate::db::ops::with_db_log;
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
        with_db_log("DB/connect", None, async {
            let pool = pool_options
                .connect_with(connect_options)
                .await
                .map_err(|err| {
                    exception!(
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

    pub async fn begin(&self) -> Result<Tx<'_>, Exception> {
        with_db_log("DB/begin", None, async {
            let inner = self
                .pool
                .begin()
                .await
                .map_err(|err| to_exception("begin transaction failed", err))?;
            Ok(Tx::new(inner))
        })
        .await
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

    pub async fn migrate_sqlx(&self, migrator: &Migrator) -> Result<(), Exception> {
        with_db_log("DB/migrate", None, async {
            migrator.run(&self.pool).await.map_err(|err| {
                exception!(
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

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn parse_url_accepts_postgres_schemes() {
        parse_url("postgres://user:pass@localhost:5432/app").unwrap();
        parse_url("postgresql://user:pass@localhost:5432/app?sslmode=require").unwrap();
    }

    #[test]
    fn parse_url_rejects_other_schemes_without_leaking_url() {
        let err = parse_url("mysql://secret_user:secret_pass@localhost:3306/app").unwrap_err();
        assert_eq!(err.code(), DB_URL_INVALID);
        assert!(!err.message().contains("secret_pass"));
        assert!(!err.message().contains("mysql"));
    }
}
