use std::collections::BTreeMap;
use std::fmt;
use std::time::Duration;
use std::time::Instant;

use bytes::Bytes;
use chrono::Utc;
use google_cloud_auth::credentials::anonymous;
use google_cloud_auth::signer::Signer;
use google_cloud_storage::client::Storage;
use google_cloud_storage::client::StorageControl;
use google_cloud_storage::model::Object;
use google_cloud_wkt::FieldMask;

use crate::exception;
use crate::exception::Exception;
use crate::gcp::error::CLIENT_BUILD_FAILED;
use crate::gcp::error::PRECONDITION_FAILED;
use crate::gcp::error::RESOURCE_NOT_FOUND;
use crate::gcp::error::to_exception;
use crate::gcp::storage::list::ListPage;
use crate::gcp::storage::list::ListQuery;
use crate::gcp::storage::object::ObjectMeta;
use crate::gcp::storage::object::ObjectReader;
use crate::gcp::storage::public_url::public_url;
use crate::gcp::storage::put_request::PutBody;
use crate::gcp::storage::put_request::PutRequest;
use crate::gcp::storage::put_request::open_upload_file;
use crate::gcp::storage::signed_url::build_signer;
use crate::gcp::storage::signed_url::content_disposition_value;
use crate::gcp::storage::signed_url::signed_get;
use crate::gcp::storage::signed_url::validate_lifetime;
use crate::gcp::storage::validate::validate_bucket;
use crate::gcp::storage::validate::validate_metadata;
use crate::gcp::storage::validate::validate_object_name;
use crate::logging::LogEvent;
use crate::logging::record;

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
    ) -> Result<Self, Exception> {
        let signer = build_signer(signer_email)?;
        Self::connect(bucket_name.into(), Some(signer)).await
    }

    pub async fn connect_public_with_adc(
        bucket_name: impl Into<String>,
    ) -> Result<Self, Exception> {
        Self::connect(bucket_name.into(), None).await
    }

    pub async fn connect_anonymous(bucket_name: impl Into<String>) -> Result<Self, Exception> {
        Self::connect_anonymous_to(bucket_name.into(), None).await
    }

    pub async fn connect_anonymous_with_endpoint(
        bucket_name: impl Into<String>,
        endpoint: impl Into<String>,
    ) -> Result<Self, Exception> {
        Self::connect_anonymous_to(bucket_name.into(), Some(endpoint.into())).await
    }

    pub fn public_url(&self, name: &str) -> Result<String, Exception> {
        validate_object_name(name)?;
        Ok(public_url(&self.bucket, name))
    }

    pub async fn read_object(&self, name: &str) -> Result<Option<ObjectReader>, Exception> {
        validate_object_name(name)?;
        let result = self
            .with_operation_log("read", name, async {
                let response = Box::pin(self.storage.read_object(&self.bucket_path, name).send())
                    .await
                    .map_err(|err| to_exception("open object failed", err))?;
                Ok(ObjectReader { response })
            })
            .await;
        none_if_not_found(result)
    }

    pub async fn get_object_meta(&self, name: &str) -> Result<Option<ObjectMeta>, Exception> {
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
                Ok(ObjectMeta::from(object))
            })
            .await;
        none_if_not_found(result)
    }

    pub async fn list_objects(&self, query: &ListQuery) -> Result<ListPage, Exception> {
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
            Ok(ListPage::from_response(response))
        })
        .await
    }

    pub async fn write_object(&self, request: &PutRequest) -> Result<ObjectMeta, Exception> {
        let name = request.name.as_str();
        let options = &request.options;
        validate_object_name(name)?;
        let content_type = options.content_type_or_default()?;
        validate_metadata(&options.metadata)?;
        let metadata = options.metadata.clone();
        let bucket_path = &self.bucket_path;
        self.with_operation_log("write", name, async {
            let result = match &request.body {
                PutBody::Bytes(bytes) => {
                    Box::pin(
                        self.storage
                            .write_object(bucket_path, name, Bytes::copy_from_slice(bytes))
                            .set_content_type(content_type)
                            .set_metadata(metadata)
                            .send_unbuffered(),
                    )
                    .await
                }
                PutBody::File(path) => {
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
            Ok(ObjectMeta::from(object))
        })
        .await
    }

    pub async fn copy_object(&self, from: &str, to: &str) -> Result<ObjectMeta, Exception> {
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
                    return step.resource.map(ObjectMeta::from).ok_or_else(|| {
                        exception!(code = COPY_NO_OBJECT, "rewrite gave no object")
                    });
                }
                if step.rewrite_token == token {
                    return Err(exception!(
                        code = COPY_TOKEN_STUCK,
                        "rewrite token did not change"
                    ));
                }
                token = step.rewrite_token;
            }
            Err(exception!(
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
    ) -> Result<ObjectMeta, Exception> {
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

    pub async fn delete_object(&self, name: &str) -> Result<(), Exception> {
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
        none_if_not_found(result).map(|_| ())
    }

    pub async fn move_object(&self, from: &str, to: &str) -> Result<ObjectMeta, Exception> {
        if from == to {
            return Err(exception!(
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
    ) -> Result<String, Exception> {
        validate_object_name(name)?;
        let lifetime = validate_lifetime(expires_in)?;
        let disposition = match attachment_filename {
            Some(filename) => Some(content_disposition_value(filename)?),
            None => None,
        };
        let Some(signer) = &self.signer else {
            return Err(exception!(
                code = SIGNER_MISSING,
                "a public bucket client has no URL signer"
            ));
        };
        self.with_operation_log("sign", name, async {
            let email = signer.client_email().await.map_err(|err| {
                exception!(code = SIGN_URL_FAILED, "sign URL failed", source = err)
            })?;
            let signed = signed_get(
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
                    exception!(code = SIGN_URL_FAILED, "sign URL failed", source = err)
                })?;
            Ok(format!(
                "{}&X-Goog-Signature={}",
                signed.url,
                hex::encode(raw)
            ))
        })
        .await
    }

    async fn connect(bucket: String, signer: Option<Signer>) -> Result<Self, Exception> {
        validate_bucket(&bucket)?;
        let build_failed = |err| {
            exception!(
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

    async fn connect_anonymous_to(
        bucket: String,
        endpoint: Option<String>,
    ) -> Result<Self, Exception> {
        validate_bucket(&bucket)?;
        let build_failed = |err| {
            exception!(
                code = CLIENT_BUILD_FAILED,
                "cannot build the client",
                source = err
            )
        };
        let credentials = anonymous::Builder::new().build();
        let mut storage = Storage::builder().with_credentials(credentials.clone());
        let mut control = StorageControl::builder().with_credentials(credentials);
        if let Some(endpoint) = endpoint {
            storage = storage.with_endpoint(&endpoint);
            control = control.with_endpoint(endpoint);
        }
        let storage = storage.build().await.map_err(build_failed)?;
        let control = control.build().await.map_err(build_failed)?;
        Ok(Self {
            bucket_path: format!("projects/_/buckets/{bucket}"),
            bucket,
            storage,
            control,
            signer: None,
        })
    }

    async fn merge_metadata_once(
        &self,
        name: &str,
        metadata: &BTreeMap<String, String>,
    ) -> Result<ObjectMeta, Exception> {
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
        Ok(ObjectMeta::from(updated))
    }

    async fn rollback_failed_move(&self, from: &str, to: &str, delete_err: Exception) -> Exception {
        let kind = delete_err.code();
        let message = match self.get_object_meta(from).await {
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
        exception!(code = kind, message, source = delete_err)
    }

    async fn with_operation_log<T>(
        &self,
        operation: &str,
        object: &str,
        work: impl Future<Output = Result<T, Exception>>,
    ) -> Result<T, Exception> {
        let started = Instant::now();
        let result = work.await;
        if let Err(err) = &result
            && let Some(event) = operation_log_event(operation, object, &self.bucket, err)
        {
            record(event.with_latency(started.elapsed()));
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

pub fn operation_log_event(
    operation: &str,
    object: &str,
    bucket: &str,
    err: &Exception,
) -> Option<LogEvent> {
    if err.code() == RESOURCE_NOT_FOUND {
        return None;
    }
    Some(
        LogEvent::error(format!("GCS/{operation}:/{object}"), String::from(err))
            .with_extra("bucket", bucket),
    )
}

pub fn none_if_not_found<T>(result: Result<T, Exception>) -> Result<Option<T>, Exception> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(err) if err.code() == RESOURCE_NOT_FOUND => Ok(None),
        Err(err) => Err(err),
    }
}

#[cfg(test)]
mod test {
    use std::env;
    use std::ffi::OsString;
    use std::io::Read as _;
    use std::io::Write as _;
    use std::net::TcpListener;
    use std::thread;

    use tokio::sync::Mutex;
    use tokio::task;
    use tokio::time::timeout;

    use super::*;
    use crate::gcp::storage::BUCKET_NAME_INVALID;
    use crate::logging::LogLevel;

    static ENV_LOCK: Mutex<()> = Mutex::const_new(());

    #[test]
    fn a_missing_object_writes_no_operations_record() {
        let missing = exception!(code = "RESOURCE_NOT_FOUND", "gone");
        assert!(operation_log_event("read", "notes.txt", "my-bucket", &missing).is_none());
    }

    #[test]
    fn a_failed_operation_writes_an_error_record() {
        let err = exception!(code = "API_FAILED", "put object failed");
        let event = operation_log_event("write", "notes.txt", "my-bucket", &err).unwrap();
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
        let missing = Err::<u8, _>(exception!(code = "RESOURCE_NOT_FOUND", "gone"));
        assert_eq!(none_if_not_found(missing).unwrap(), None);
        let other = Err::<u8, _>(exception!(code = "API_FAILED", "bad"));
        none_if_not_found(other).unwrap_err();
        assert_eq!(none_if_not_found(Ok(1_u8)).unwrap(), Some(1));
    }

    #[tokio::test]
    async fn anonymous_connect_succeeds_with_no_credentials() {
        let _lock = ENV_LOCK.lock().await;
        let _credentials = EnvRestore::remove("GOOGLE_APPLICATION_CREDENTIALS");
        let _project = EnvRestore::remove("GOOGLE_CLOUD_PROJECT");
        let client = timeout(
            Duration::from_secs(5),
            GcsClient::connect_anonymous("my-bucket"),
        )
        .await
        .expect("anonymous connect must not wait for the metadata server")
        .unwrap();
        assert_eq!(
            client.public_url("notes.txt").unwrap(),
            "https://storage.googleapis.com/my-bucket/notes.txt"
        );
        let err = client
            .sign_download_url("notes.txt", Duration::from_secs(60), None)
            .await
            .unwrap_err();
        assert_eq!(err.code(), SIGNER_MISSING);
    }

    #[tokio::test]
    async fn anonymous_connect_succeeds_when_the_project_is_set() {
        let _lock = ENV_LOCK.lock().await;
        let _credentials = EnvRestore::remove("GOOGLE_APPLICATION_CREDENTIALS");
        let _project = EnvRestore::set("GOOGLE_CLOUD_PROJECT", "test-project");
        timeout(
            Duration::from_secs(5),
            GcsClient::connect_anonymous("my-bucket"),
        )
        .await
        .expect("anonymous connect must not wait for the metadata server")
        .unwrap();
    }

    #[tokio::test]
    async fn anonymous_connect_refuses_an_invalid_bucket_name() {
        for bad in ["", "a/b", "a b", "a\\b", "b\u{fc}cket"] {
            let err = GcsClient::connect_anonymous(bad).await.unwrap_err();
            assert_eq!(err.code(), BUCKET_NAME_INVALID);
        }
    }

    #[tokio::test]
    async fn anonymous_connect_with_endpoint_sends_the_read_to_that_endpoint() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buf = [0_u8; 1024];
            let _ = stream.read(&mut buf);
            stream
                .write_all(b"HTTP/1.1 404 Not Found\r\ncontent-length: 0\r\n\r\n")
                .unwrap();
        });
        let client =
            GcsClient::connect_anonymous_with_endpoint("my-bucket", format!("http://{addr}"))
                .await
                .unwrap();
        let _ = timeout(Duration::from_secs(5), client.read_object("notes.txt"))
            .await
            .expect("the read must use the given endpoint");
        timeout(
            Duration::from_secs(5),
            task::spawn_blocking(move || server.join().unwrap()),
        )
        .await
        .expect("the local endpoint must receive the read")
        .unwrap();
    }

    struct EnvRestore {
        name: &'static str,
        value: Option<OsString>,
    }

    impl EnvRestore {
        fn remove(name: &'static str) -> Self {
            let value = env::var_os(name);
            unsafe {
                env::remove_var(name);
            }
            Self { name, value }
        }

        fn set(name: &'static str, value: &str) -> Self {
            let previous = env::var_os(name);
            unsafe {
                env::set_var(name, value);
            }
            Self {
                name,
                value: previous,
            }
        }
    }

    impl Drop for EnvRestore {
        fn drop(&mut self) {
            unsafe {
                match &self.value {
                    Some(value) => env::set_var(self.name, value),
                    None => env::remove_var(self.name),
                }
            }
        }
    }
}
