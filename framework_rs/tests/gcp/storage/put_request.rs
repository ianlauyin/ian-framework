use std::{env, fs, process};

use ian_framework_rs::gcp::storage::put_request::*;

fn options(content_type: Option<&str>) -> PutOptions {
    PutOptions {
        content_type: content_type.map(str::to_owned),
        ..PutOptions::default()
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
