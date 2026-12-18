use std::collections::BTreeMap;
use std::path::Path;
use std::path::PathBuf;

use tokio::fs::File;

use crate::app_error;
use crate::app_error::AppError;

pub const CONTENT_TYPE_INVALID: &str = "CONTENT_TYPE_INVALID";
pub const FILE_METADATA_FAILED: &str = "FILE_METADATA_FAILED";
pub const FILE_OPEN_FAILED: &str = "FILE_OPEN_FAILED";
pub const NOT_A_FILE: &str = "NOT_A_FILE";

const DEFAULT_CONTENT_TYPE: &str = "application/octet-stream";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteObjectRequest {
    pub name: String,
    pub body: ObjectWriteBody,
    pub options: ObjectWriteOptions,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ObjectWriteBody {
    Bytes(Vec<u8>),
    File(PathBuf),
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ObjectWriteOptions {
    pub content_type: Option<String>,
    pub metadata: BTreeMap<String, String>,
}

impl ObjectWriteOptions {
    pub fn content_type_or_default(&self) -> Result<&str, AppError> {
        match &self.content_type {
            Some(value) => {
                if value.is_empty() || !value.bytes().all(|byte| (0x20..=0x7e).contains(&byte)) {
                    return Err(app_error!(
                        code = CONTENT_TYPE_INVALID,
                        "content type is empty or is not printable ASCII",
                    ));
                }
                Ok(value)
            }
            None => Ok(DEFAULT_CONTENT_TYPE),
        }
    }
}

pub async fn open_upload_file(path: &Path) -> Result<File, AppError> {
    let file = File::open(path).await.map_err(|err| {
        app_error!(
            code = FILE_OPEN_FAILED,
            "cannot open the file",
            source = err,
        )
    })?;
    let meta = file.metadata().await.map_err(|err| {
        app_error!(
            code = FILE_METADATA_FAILED,
            "cannot read the file metadata",
            source = err,
        )
    })?;
    if !meta.is_file() {
        return Err(app_error!(code = NOT_A_FILE, "the path is not a file"));
    }
    Ok(file)
}

#[cfg(test)]
mod test {
    use super::*;
    use std::env;
    use std::fs;
    use std::process;

    fn options(content_type: Option<&str>) -> ObjectWriteOptions {
        ObjectWriteOptions {
            content_type: content_type.map(str::to_owned),
            ..ObjectWriteOptions::default()
        }
    }

    #[test]
    fn the_default_content_type_is_a_byte_stream() {
        assert_eq!(
            options(None).content_type_or_default().unwrap(),
            "application/octet-stream"
        );
    }

    #[test]
    fn a_content_type_must_be_printable_ascii_and_not_empty() {
        assert_eq!(
            options(Some("text/plain"))
                .content_type_or_default()
                .unwrap(),
            "text/plain"
        );
        for bad in ["", "text/\nplain", "text/\u{e9}"] {
            options(Some(bad)).content_type_or_default().unwrap_err();
        }
    }

    #[tokio::test]
    async fn a_missing_file_message_contains_no_path() {
        let path = env::temp_dir().join(format!("my-app-missing-{}", process::id()));
        let error = open_upload_file(&path).await.unwrap_err();
        assert_eq!(error.code(), FILE_OPEN_FAILED);
        assert_eq!(error.message(), "cannot open the file");
    }

    #[tokio::test]
    async fn a_directory_message_contains_no_path() {
        let path = env::temp_dir().join(format!("my-app-dir-{}", process::id()));
        fs::create_dir_all(&path).unwrap();
        let error = open_upload_file(&path).await.unwrap_err();
        let _ = fs::remove_dir(&path);
        assert_eq!(error.code(), NOT_A_FILE);
        assert_eq!(error.message(), "the path is not a file");
    }
}
