use std::str;

use google_cloud_secretmanager_v1::client::SecretManagerService;
use tokio::sync::OnceCell;

use crate::exception;
use crate::exception::Exception;
use crate::gcp::error::CLIENT_BUILD_FAILED;
use crate::gcp::error::RESOURCE_NOT_FOUND;
use crate::gcp::error::error_code;
use crate::gcp::error::to_exception;
use crate::gcp::project::is_safe_name;
use crate::gcp::project::resolve_project;

static SECRET_MANAGER: OnceCell<Option<SecretManager>> = OnceCell::const_new();

pub const SECRET_ID_INVALID: &str = "SECRET_ID_INVALID";
pub const SECRET_VALUE_EMPTY: &str = "SECRET_VALUE_EMPTY";
pub const SECRET_VALUE_NOT_UTF8: &str = "SECRET_VALUE_NOT_UTF8";

pub struct SecretManager {
    client: SecretManagerService,
    project: String,
}

impl SecretManager {
    pub async fn shared() -> Result<Option<&'static SecretManager>, Exception> {
        let state = SECRET_MANAGER.get_or_try_init(Self::connect).await?;
        Ok(state.as_ref())
    }

    pub async fn access_latest(&self, secret: &str) -> Result<Option<String>, Exception> {
        if !is_safe_name(secret) {
            return Err(exception!(
                code = SECRET_ID_INVALID,
                "secret id has a character that is not valid",
            ));
        }
        let name = format!("projects/{}/secrets/{secret}/versions/latest", self.project);
        let response = match self
            .client
            .access_secret_version()
            .set_name(name)
            .send()
            .await
        {
            Ok(response) => response,
            Err(err) if error_code(&err) == RESOURCE_NOT_FOUND => return Ok(None),
            Err(err) => return Err(to_exception("secret manager access failed", err)),
        };
        let data = response.payload.map(|payload| payload.data);
        parse_secret_value(data.as_deref().unwrap_or_default()).map(Some)
    }

    async fn connect() -> Result<Option<Self>, Exception> {
        let Some(project) = resolve_project().await? else {
            return Ok(None);
        };
        let client = SecretManagerService::builder()
            .build()
            .await
            .map_err(|err| {
                exception!(
                    code = CLIENT_BUILD_FAILED,
                    "cannot build the client",
                    source = err
                )
            })?;
        Ok(Some(Self { client, project }))
    }
}

pub fn parse_secret_value(data: &[u8]) -> Result<String, Exception> {
    let value = str::from_utf8(data)
        .map_err(|_err| exception!(code = SECRET_VALUE_NOT_UTF8, "secret value is not UTF-8"))?
        .trim();
    if value.is_empty() {
        return Err(exception!(
            code = SECRET_VALUE_EMPTY,
            "secret value is empty"
        ));
    }
    Ok(value.to_owned())
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn a_secret_value_loses_its_surrounding_whitespace() {
        assert_eq!(parse_secret_value(b" value\n").unwrap(), "value");
    }

    #[test]
    fn a_secret_value_must_be_text_and_not_empty() {
        let not_utf8 = parse_secret_value(&[0xff, 0xfe]).unwrap_err();
        assert_eq!(not_utf8.code(), "SECRET_VALUE_NOT_UTF8");
        let empty = parse_secret_value(b" \n").unwrap_err();
        assert_eq!(empty.code(), "SECRET_VALUE_EMPTY");
    }
}
