use std::collections::BTreeMap;

use crate::app_error;
use crate::app_error::AppError;

pub const BUCKET_NAME_INVALID: &str = "BUCKET_NAME_INVALID";
pub const METADATA_INVALID: &str = "METADATA_INVALID";
pub const OBJECT_NAME_INVALID: &str = "OBJECT_NAME_INVALID";

pub const MAX_OBJECT_NAME_BYTES: usize = 1024;

pub fn validate_object_name(name: &str) -> Result<(), AppError> {
    if name.is_empty()
        || name.len() > MAX_OBJECT_NAME_BYTES
        || name == "."
        || name == ".."
        || name.contains(['\r', '\n'])
    {
        return Err(app_error!(
            code = OBJECT_NAME_INVALID,
            "object name is empty, too long, `.`, `..` or contains a line break",
        ));
    }
    Ok(())
}

pub fn validate_metadata(metadata: &BTreeMap<String, String>) -> Result<(), AppError> {
    for (key, value) in metadata {
        if key.is_empty() || key.contains(['\r', '\n']) || value.contains(['\r', '\n']) {
            return Err(app_error!(
                code = METADATA_INVALID,
                "metadata key is empty or metadata contains a line break",
            ));
        }
    }
    Ok(())
}

pub fn validate_bucket_name(bucket_name: &str) -> Result<(), AppError> {
    if bucket_name.is_empty()
        || bucket_name.contains(['/', '\\', ' ', '\r', '\n'])
        || !bucket_name.is_ascii()
    {
        return Err(app_error!(
            code = BUCKET_NAME_INVALID,
            "bucket name is empty or contains a forbidden character",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn an_empty_dot_long_or_multiline_object_name_is_refused() {
        validate_object_name("a/b.txt").unwrap();
        validate_object_name(&"a".repeat(MAX_OBJECT_NAME_BYTES)).unwrap();
        for bad in ["", ".", "..", "a\nb"] {
            assert!(validate_object_name(bad).is_err());
        }
        assert!(validate_object_name(&"a".repeat(MAX_OBJECT_NAME_BYTES + 1)).is_err());
    }

    #[test]
    fn metadata_must_have_no_empty_key_and_no_line_break() {
        let map = |key: &str, value: &str| BTreeMap::from([(key.to_owned(), value.to_owned())]);
        validate_metadata(&map("k", "v")).unwrap();
        assert!(validate_metadata(&map("", "v")).is_err());
        assert!(validate_metadata(&map("k\n", "v")).is_err());
        assert!(validate_metadata(&map("k", "v\r")).is_err());
    }

    #[test]
    fn a_bucket_name_with_a_separator_space_or_non_ascii_is_refused() {
        validate_bucket_name("my-bucket").unwrap();
        for bad in ["", "a/b", "a b", "a\\b", "b\u{fc}cket"] {
            assert!(validate_bucket_name(bad).is_err());
        }
    }
}
