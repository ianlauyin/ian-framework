use sqlx::Arguments as _;
use sqlx::AssertSqlSafe;
use sqlx::Encode;
use sqlx::FromRow;
use sqlx::Postgres;
use sqlx::Type;
use sqlx::postgres::PgArguments;
use sqlx::postgres::PgRow;
use sqlx::query::Query;
use sqlx::query::QueryAs;
use sqlx::query::QueryScalar;

use crate::db::error::DB_INVALID_QUERY;
use crate::exception;
use crate::exception::Exception;

pub struct PgQueryBuilder {
    sql: String,
    args: PgArguments,
    error: Option<Exception>,
}

impl PgQueryBuilder {
    pub fn new(init: impl Into<String>) -> Self {
        Self {
            sql: init.into(),
            args: PgArguments::default(),
            error: None,
        }
    }

    pub fn push(&mut self, fragment: &str) -> &mut Self {
        self.sql.push_str(fragment);
        self
    }

    pub fn push_bind<'t, T>(&mut self, value: T) -> &mut Self
    where
        T: Encode<'t, Postgres> + Type<Postgres>,
    {
        if self.error.is_some() {
            return self;
        }
        if self.args.add(value).is_err() {
            self.error = Some(exception!(
                code = DB_INVALID_QUERY,
                "failed to encode query parameter"
            ));
            return self;
        }
        let _ = self.args.format_placeholder(&mut self.sql);
        self
    }

    pub const fn separated(&mut self, separator: &'static str) -> Separated<'_> {
        Separated {
            builder: self,
            separator,
            first: true,
        }
    }

    pub fn into_sql(self) -> Result<String, Exception> {
        if let Some(err) = self.error {
            return Err(err);
        }
        Ok(self.sql)
    }

    pub fn build(self) -> Result<Query<'static, Postgres, PgArguments>, Exception> {
        let (sql, args) = self.into_parts()?;
        Ok(sqlx::query_with(AssertSqlSafe(sql), args))
    }

    pub fn build_query_as<M>(self) -> Result<QueryAs<'static, Postgres, M, PgArguments>, Exception>
    where
        M: for<'r> FromRow<'r, PgRow>,
    {
        let (sql, args) = self.into_parts()?;
        Ok(sqlx::query_as_with(AssertSqlSafe(sql), args))
    }

    pub fn build_query_scalar<O>(
        self,
    ) -> Result<QueryScalar<'static, Postgres, O, PgArguments>, Exception>
    where
        (O,): for<'r> FromRow<'r, PgRow>,
    {
        let (sql, args) = self.into_parts()?;
        Ok(sqlx::query_scalar_with(AssertSqlSafe(sql), args))
    }

    fn into_parts(self) -> Result<(String, PgArguments), Exception> {
        if let Some(err) = self.error {
            return Err(err);
        }
        Ok((self.sql, self.args))
    }
}

pub struct Separated<'a> {
    builder: &'a mut PgQueryBuilder,
    separator: &'static str,
    first: bool,
}

impl Separated<'_> {
    pub fn push_bind<'t, T>(&mut self, value: T) -> &mut Self
    where
        T: Encode<'t, Postgres> + Type<Postgres>,
    {
        if !self.first {
            self.builder.push(self.separator);
        }
        self.first = false;
        self.builder.push_bind(value);
        self
    }
}

pub(crate) fn push_ident(builder: &mut PgQueryBuilder, ident: &str) {
    builder.push("\"");
    builder.push(ident);
    builder.push("\"");
}

pub(crate) fn push_columns(builder: &mut PgQueryBuilder, columns: &[&str]) {
    for (index, col) in columns.iter().enumerate() {
        if index > 0 {
            builder.push(", ");
        }
        push_ident(builder, col);
    }
}
