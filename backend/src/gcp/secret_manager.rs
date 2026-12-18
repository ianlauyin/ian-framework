use std::str;

use google_cloud_secretmanager_v1::client::SecretManagerService;
use tokio::sync::OnceCell;

use crate::app_error;
use crate::app_error::AppError;
use crate::gcp::error::CLIENT_BUILD_FAILED;
use crate::gcp::error::RESOURCE_NOT_FOUND;
use crate::gcp::error::error_code;
use crate::gcp::error::to_exception;
use crate::gcp::project::is_valid_resource_id_segment;
use crate::gcp::project::resolve_project_id;

static SECRET_MANAGER: OnceCell<Option<SecretManagerClient>> = OnceCell::const_new();

pub const SECRET_ID_INVALID: &str = "SECRET_ID_INVALID";
pub const SECRET_VALUE_EMPTY: &str = "SECRET_VALUE_EMPTY";
pub const SECRET_VALUE_NOT_UTF8: &str = "SECRET_VALUE_NOT_UTF8";

pub struct SecretManagerClient {
    client: SecretManagerService,
    project: String,
}

impl SecretManagerClient {
    pub async fn shared_client() -> Result<Option<&'static SecretManagerClient>, AppError> {
        let state = SECRET_MANAGER.get_or_try_init(Self::connect).await?;
        Ok(state.as_ref())
    }

    pub async fn access_latest_secret_text(
        &self,
        secret: &str,
    ) -> Result<Option<String>, AppError> {
        if !is_valid_resource_id_segment(secret) {
            return Err(app_error!(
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
        decode_secret_text(data.as_deref().unwrap_or_default()).map(Some)
    }

    async fn connect() -> Result<Option<Self>, AppError> {
        let Some(project) = resolve_project_id().await? else {
            return Ok(None);
        };
        let client = SecretManagerService::builder()
            .build()
            .await
            .map_err(|err| {
                app_error!(
                    code = CLIENT_BUILD_FAILED,
                    "cannot build the client",
                    source = err
                )
            })?;
        Ok(Some(Self { client, project }))
    }
}

pub fn decode_secret_text(data: &[u8]) -> Result<String, AppError> {
    let value = str::from_utf8(data)
        .map_err(|_err| app_error!(code = SECRET_VALUE_NOT_UTF8, "secret value is not UTF-8"))?
        .trim();
    if value.is_empty() {
        return Err(app_error!(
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
        assert_eq!(decode_secret_text(b" value\n").unwrap(), "value");
    }

    #[test]
    fn a_secret_value_must_be_text_and_not_empty() {
        let not_utf8 = decode_secret_text(&[0xff, 0xfe]).unwrap_err();
        assert_eq!(not_utf8.code(), "SECRET_VALUE_NOT_UTF8");
        let empty = decode_secret_text(b" \n").unwrap_err();
        assert_eq!(empty.code(), "SECRET_VALUE_EMPTY");
    }
}
