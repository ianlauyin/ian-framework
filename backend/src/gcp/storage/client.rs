use std::collections::BTreeMap;
use std::fmt;
use std::time::Duration;
use std::time::Instant;

use bytes::Bytes;
use chrono::Utc;
use google_cloud_auth::signer::Signer;
use google_cloud_storage::client::Storage;
use google_cloud_storage::client::StorageControl;
use google_cloud_storage::model::Object;
use google_cloud_wkt::FieldMask;

use crate::app_error;
use crate::app_error::AppError;
use crate::gcp::error::CLIENT_BUILD_FAILED;
use crate::gcp::error::PRECONDITION_FAILED;
use crate::gcp::error::RESOURCE_NOT_FOUND;
use crate::gcp::error::to_exception;
use crate::gcp::storage::list::ListObjectsQuery;
use crate::gcp::storage::list::ObjectListPage;
use crate::gcp::storage::object::ObjectMetadata;
use crate::gcp::storage::object::ObjectReader;
use crate::gcp::storage::public_url::public_url;
use crate::gcp::storage::signed_url::attachment_content_disposition;
use crate::gcp::storage::signed_url::build_get_url_signing_input;
use crate::gcp::storage::signed_url::build_signer;
use crate::gcp::storage::signed_url::validate_signed_url_lifetime;
use crate::gcp::storage::validate::validate_bucket_name;
use crate::gcp::storage::validate::validate_metadata;
use crate::gcp::storage::validate::validate_object_name;
use crate::gcp::storage::write_request::ObjectWriteBody;
use crate::gcp::storage::write_request::WriteObjectRequest;
use crate::gcp::storage::write_request::open_upload_file;
use crate::logging::LogEvent;
use crate::logging::record_event;

pub const MOVE_SAME_OBJECT: &str = "MOVE_SAME_OBJECT";
pub const COPY_NO_OBJECT: &str = "COPY_NO_OBJECT";
pub const COPY_STEP_LIMIT: &str = "COPY_STEP_LIMIT";
pub const COPY_TOKEN_STUCK: &str = "COPY_TOKEN_STUCK";
pub const SIGN_URL_FAILED: &str = "SIGN_URL_FAILED";
pub const SIGNER_MISSING: &str = "SIGNER_MISSING";

const MAX_COPY_STEPS: u32 = 10_000;
const MAX_MERGE_ATTEMPTS: u32 = 3;

#[derive(Clone)]
pub struct GcsClient {
    bucket: String,
    bucket_path: String,
    storage: Storage,
    control: StorageControl,
    signer: Option<Signer>,
}

impl GcsClient {
    pub async fn connect_with_adc(
        bucket_name: impl Into<String>,
        signer_email: Option<&str>,
    ) -> Result<Self, AppError> {
        let signer = build_signer(signer_email)?;
        Self::connect(bucket_name.into(), Some(signer)).await
    }

    pub async fn connect_public_with_adc(bucket_name: impl Into<String>) -> Result<Self, AppError> {
        Self::connect(bucket_name.into(), None).await
    }

    pub fn public_url(&self, name: &str) -> Result<String, AppError> {
        validate_object_name(name)?;
        Ok(public_url(&self.bucket, name))
    }

    pub async fn read_object(&self, name: &str) -> Result<Option<ObjectReader>, AppError> {
        validate_object_name(name)?;
        let result = self
            .with_operation_log("read", name, async {
                let response = Box::pin(self.storage.read_object(&self.bucket_path, name).send())
                    .await
                    .map_err(|err| to_exception("open object failed", err))?;
                Ok(ObjectReader { response })
            })
            .await;
        optional_gcs_result(result)
    }

    pub async fn get_object_metadata(
        &self,
        name: &str,
    ) -> Result<Option<ObjectMetadata>, AppError> {
        validate_object_name(name)?;
        let result = self
            .with_operation_log("get_meta", name, async {
                let object = self
                    .control
                    .get_object()
                    .set_bucket(&self.bucket_path)
                    .set_object(name)
                    .send()
                    .await
                    .map_err(|err| to_exception("stat object failed", err))?;
                Ok(ObjectMetadata::from(object))
            })
            .await;
        optional_gcs_result(result)
    }

    pub async fn list_objects(&self, query: &ListObjectsQuery) -> Result<ObjectListPage, AppError> {
        let prefix = query.prefix.as_deref().unwrap_or_default();
        self.with_operation_log("list", prefix, async {
            let mut request = self.control.list_objects().set_parent(&self.bucket_path);
            if let Some(prefix) = &query.prefix {
                request = request.set_prefix(prefix);
            }
            if let Some(delimiter) = &query.delimiter {
                request = request.set_delimiter(delimiter);
            }
            if let Some(token) = &query.page_token {
                request = request.set_page_token(token);
            }
            if let Some(max) = query.max_results {
                request = request.set_page_size(i32::try_from(max).unwrap_or(i32::MAX));
            }
            let response = request
                .send()
                .await
                .map_err(|err| to_exception("list objects failed", err))?;
            Ok(ObjectListPage::from_response(response))
        })
        .await
    }

    pub async fn write_object(
        &self,
        request: &WriteObjectRequest,
    ) -> Result<ObjectMetadata, AppError> {
        let name = request.name.as_str();
        let options = &request.options;
        validate_object_name(name)?;
        let content_type = options.content_type_or_default()?;
        validate_metadata(&options.metadata)?;
        let metadata = options.metadata.clone();
        let bucket_path = &self.bucket_path;
        self.with_operation_log("write", name, async {
            let result = match &request.body {
                ObjectWriteBody::Bytes(bytes) => {
                    Box::pin(
                        self.storage
                            .write_object(bucket_path, name, Bytes::copy_from_slice(bytes))
                            .set_content_type(content_type)
                            .set_metadata(metadata)
                            .send_unbuffered(),
                    )
                    .await
                }
                ObjectWriteBody::File(path) => {
                    let file = open_upload_file(path).await?;
                    Box::pin(
                        self.storage
                            .write_object(bucket_path, name, file)
                            .set_content_type(content_type)
                            .set_metadata(metadata)
                            .send_unbuffered(),
                    )
                    .await
                }
            };
            let object = result.map_err(|err| to_exception("put object failed", err))?;
            Ok(ObjectMetadata::from(object))
        })
        .await
    }

    pub async fn copy_object(&self, from: &str, to: &str) -> Result<ObjectMetadata, AppError> {
        validate_object_name(from)?;
        validate_object_name(to)?;
        self.with_operation_log("copy", from, async {
            let mut token = String::new();
            for _ in 0..MAX_COPY_STEPS {
                let step = self
                    .control
                    .rewrite_object()
                    .set_source_bucket(&self.bucket_path)
                    .set_source_object(from)
                    .set_destination_bucket(&self.bucket_path)
                    .set_destination_name(to)
                    .set_rewrite_token(&token)
                    .send()
                    .await
                    .map_err(|err| to_exception("rewrite object failed", err))?;
                if step.done {
                    return step.resource.map(ObjectMetadata::from).ok_or_else(|| {
                        app_error!(code = COPY_NO_OBJECT, "rewrite gave no object")
                    });
                }
                if step.rewrite_token == token {
                    return Err(app_error!(
                        code = COPY_TOKEN_STUCK,
                        "rewrite token did not change"
                    ));
                }
                token = step.rewrite_token;
            }
            Err(app_error!(
                code = COPY_STEP_LIMIT,
                "rewrite did not finish within the step limit",
            ))
        })
        .await
    }

    pub async fn merge_object_metadata(
        &self,
        name: &str,
        metadata: &BTreeMap<String, String>,
    ) -> Result<ObjectMetadata, AppError> {
        validate_object_name(name)?;
        validate_metadata(metadata)?;
        self.with_operation_log("merge_metadata", name, async {
            let mut attempt = 1;
            loop {
                match self.merge_metadata_once(name, metadata).await {
                    Err(err)
                        if err.code() == PRECONDITION_FAILED && attempt < MAX_MERGE_ATTEMPTS =>
                    {
                        attempt += 1;
                    }
                    result => return result,
                }
            }
        })
        .await
    }

    pub async fn delete_object(&self, name: &str) -> Result<(), AppError> {
        validate_object_name(name)?;
        let result = self
            .with_operation_log("delete", name, async {
                self.control
                    .delete_object()
                    .set_bucket(&self.bucket_path)
                    .set_object(name)
                    .send()
                    .await
                    .map_err(|err| to_exception("delete object failed", err))
            })
            .await;
        optional_gcs_result(result).map(|_| ())
    }

    pub async fn move_object(&self, from: &str, to: &str) -> Result<ObjectMetadata, AppError> {
        if from == to {
            return Err(app_error!(
                code = MOVE_SAME_OBJECT,
                "move source and destination are the same object",
            ));
        }
        let meta = self.copy_object(from, to).await?;
        match self.delete_object(from).await {
            Ok(()) => Ok(meta),
            Err(delete_err) => Err(self.rollback_failed_move(from, to, delete_err).await),
        }
    }

    pub async fn sign_download_url(
        &self,
        name: &str,
        expires_in: Duration,
        attachment_filename: Option<&str>,
    ) -> Result<String, AppError> {
        validate_object_name(name)?;
        let lifetime = validate_signed_url_lifetime(expires_in)?;
        let disposition = match attachment_filename {
            Some(filename) => Some(attachment_content_disposition(filename)?),
            None => None,
        };
        let Some(signer) = &self.signer else {
            return Err(app_error!(
                code = SIGNER_MISSING,
                "a public bucket client has no URL signer"
            ));
        };
        self.with_operation_log("sign", name, async {
            let email = signer.client_email().await.map_err(|err| {
                app_error!(code = SIGN_URL_FAILED, "sign URL failed", source = err)
            })?;
            let signed = build_get_url_signing_input(
                &self.bucket,
                name,
                &email,
                lifetime.as_secs(),
                Utc::now(),
                disposition.as_deref(),
            );
            let raw = signer
                .sign(signed.string_to_sign.as_str())
                .await
                .map_err(|err| {
                    app_error!(code = SIGN_URL_FAILED, "sign URL failed", source = err)
                })?;
            Ok(format!(
                "{}&X-Goog-Signature={}",
                signed.url,
                hex::encode(raw)
            ))
        })
        .await
    }

    async fn connect(bucket: String, signer: Option<Signer>) -> Result<Self, AppError> {
        validate_bucket_name(&bucket)?;
        let build_failed = |err| {
            app_error!(
                code = CLIENT_BUILD_FAILED,
                "cannot build the client",
                source = err
            )
        };
        let storage = Storage::builder().build().await.map_err(build_failed)?;
        let control = StorageControl::builder()
            .build()
            .await
            .map_err(build_failed)?;
        Ok(Self {
            bucket_path: format!("projects/_/buckets/{bucket}"),
            bucket,
            storage,
            control,
            signer,
        })
    }

    async fn merge_metadata_once(
        &self,
        name: &str,
        metadata: &BTreeMap<String, String>,
    ) -> Result<ObjectMetadata, AppError> {
        let current = self
            .control
            .get_object()
            .set_bucket(&self.bucket_path)
            .set_object(name)
            .send()
            .await
            .map_err(|err| to_exception("read object metadata failed", err))?;
        let metageneration = current.metageneration;
        let mut merged = current.metadata;
        merged.extend(metadata.clone());
        let object = Object::new()
            .set_bucket(&self.bucket_path)
            .set_name(name)
            .set_metadata(merged);
        let updated = self
            .control
            .update_object()
            .set_object(object)
            .set_if_metageneration_match(metageneration)
            .set_update_mask(FieldMask::default().set_paths(["metadata"]))
            .send()
            .await
            .map_err(|err| to_exception("patch object metadata failed", err))?;
        Ok(ObjectMetadata::from(updated))
    }

    async fn rollback_failed_move(&self, from: &str, to: &str, delete_err: AppError) -> AppError {
        let kind = delete_err.code();
        let message = match self.get_object_metadata(from).await {
            Ok(Some(_)) => match self.delete_object(to).await {
                Ok(()) => return delete_err,
                Err(cleanup_err) => format!(
                    "move left the object at both names after {}",
                    cleanup_err.code()
                ),
            },
            Ok(None) => "move left the object only at the destination".to_owned(),
            Err(check_err) => format!(
                "move may have left the object at both names after {}",
                check_err.code()
            ),
        };
        app_error!(code = kind, message, source = delete_err)
    }

    async fn with_operation_log<T>(
        &self,
        operation: &str,
        object: &str,
        work: impl Future<Output = Result<T, AppError>>,
    ) -> Result<T, AppError> {
        let started = Instant::now();
        let result = work.await;
        if let Err(err) = &result
            && let Some(event) = build_gcs_operation_event(operation, object, &self.bucket, err)
        {
            record_event(event.with_latency(started.elapsed()));
        }
        result
    }
}

impl fmt::Debug for GcsClient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GcsClient")
            .field("bucket", &self.bucket)
            .finish_non_exhaustive()
    }
}

pub fn build_gcs_operation_event(
    operation: &str,
    object: &str,
    bucket: &str,
    err: &AppError,
) -> Option<LogEvent> {
    if err.code() == RESOURCE_NOT_FOUND {
        return None;
    }
    Some(
        LogEvent::error(format!("GCS/{operation}:/{object}"), String::from(err))
            .with_extra("bucket", bucket),
    )
}

pub fn optional_gcs_result<T>(result: Result<T, AppError>) -> Result<Option<T>, AppError> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(err) if err.code() == RESOURCE_NOT_FOUND => Ok(None),
        Err(err) => Err(err),
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::logging::LogLevel;

    #[test]
    fn a_missing_object_writes_no_operations_record() {
        let missing = app_error!(code = "RESOURCE_NOT_FOUND", "gone");
        assert!(build_gcs_operation_event("read", "notes.txt", "my-bucket", &missing).is_none());
    }

    #[test]
    fn a_failed_operation_writes_an_error_record() {
        let err = app_error!(code = "API_FAILED", "put object failed");
        let event = build_gcs_operation_event("write", "notes.txt", "my-bucket", &err).unwrap();
        assert_eq!(event.action, "GCS/write:/notes.txt");
        assert_eq!(event.level, LogLevel::Error);
        assert_eq!(event.context.len(), 0);
        assert_eq!(event.extra.len(), 1);
        assert_eq!(event.extra["bucket"], "my-bucket");
        let message = event.error_message.unwrap();
        assert!(message.contains("API_FAILED"));
        assert!(message.contains("put object failed"));
    }

    #[test]
    fn only_a_missing_object_becomes_none() {
        let missing = Err::<u8, _>(app_error!(code = "RESOURCE_NOT_FOUND", "gone"));
        assert_eq!(optional_gcs_result(missing).unwrap(), None);
        let other = Err::<u8, _>(app_error!(code = "API_FAILED", "bad"));
        optional_gcs_result(other).unwrap_err();
        assert_eq!(optional_gcs_result(Ok(1_u8)).unwrap(), Some(1));
    }
}
