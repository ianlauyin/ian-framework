use std::collections::BTreeMap;
use std::fmt;
use std::pin::Pin;

use bytes::Bytes;
use chrono::DateTime;
use chrono::Utc;
use futures_util::Stream;
use futures_util::stream;
use google_cloud_storage::model::Object;
use google_cloud_storage::read_object::ReadObjectResponse;

use crate::app_error;
use crate::app_error::AppError;
use crate::gcp::error::to_exception;

pub const OBJECT_TOO_LARGE: &str = "OBJECT_TOO_LARGE";

const INTO_BYTES_LIMIT: u64 = 256 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectMetadata {
    pub name: String,
    pub size: u64,
    pub content_type: Option<String>,
    pub updated_at: Option<DateTime<Utc>>,
    pub metadata: BTreeMap<String, String>,
}

impl From<Object> for ObjectMetadata {
    fn from(object: Object) -> Self {
        Self {
            name: object.name,
            size: u64::try_from(object.size).unwrap_or_default(),
            content_type: Some(object.content_type).filter(|value| !value.is_empty()),
            updated_at: object.update_time.and_then(|time| {
                DateTime::from_timestamp(
                    time.seconds(),
                    u32::try_from(time.nanos()).unwrap_or_default(),
                )
            }),
            metadata: object.metadata.into_iter().collect(),
        }
    }
}

pub struct ObjectReader {
    pub response: ReadObjectResponse,
}

impl ObjectReader {
    pub fn into_stream(self) -> Pin<Box<dyn Stream<Item = Result<Bytes, AppError>> + Send>> {
        Box::pin(stream::unfold(self.response, |mut response| async move {
            let item = response.next().await?;
            Some((item.map_err(body_read_exception), response))
        }))
    }

    pub async fn into_bytes(mut self) -> Result<Vec<u8>, AppError> {
        if u64::try_from(self.response.object().size).is_ok_and(|size| size > INTO_BYTES_LIMIT) {
            return Err(too_large_exception());
        }
        let mut body = Vec::new();
        while let Some(chunk) = self.response.next().await {
            let chunk = chunk.map_err(body_read_exception)?;
            if (body.len() + chunk.len()) as u64 > INTO_BYTES_LIMIT {
                return Err(too_large_exception());
            }
            body.extend_from_slice(&chunk);
        }
        Ok(body)
    }
}

impl fmt::Debug for ObjectReader {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ObjectReader")
            .field("size", &self.response.object().size)
            .finish_non_exhaustive()
    }
}

fn body_read_exception(err: google_cloud_storage::Error) -> AppError {
    to_exception("read object body failed", err)
}

fn too_large_exception() -> AppError {
    app_error!(
        code = OBJECT_TOO_LARGE,
        "object is larger than the 256 MiB limit of into_bytes, so use into_stream",
    )
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn an_object_gives_its_meta() {
        let object = Object::new()
            .set_name("a.txt")
            .set_size(7)
            .set_content_type("text/plain")
            .set_metadata([("k", "v")]);
        let meta = ObjectMetadata::from(object);
        assert_eq!(meta.name, "a.txt");
        assert_eq!(meta.size, 7);
        assert_eq!(meta.content_type.as_deref(), Some("text/plain"));
        assert_eq!(meta.metadata.get("k").map(String::as_str), Some("v"));
        assert_eq!(meta.updated_at, None);
    }

    #[test]
    fn an_empty_content_type_and_a_negative_size_are_not_kept() {
        let meta = ObjectMetadata::from(Object::new().set_name("a").set_size(-1));
        assert_eq!(meta.size, 0);
        assert_eq!(meta.content_type, None);
    }
}
