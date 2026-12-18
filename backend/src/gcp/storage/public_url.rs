use crate::gcp::storage::signed_url::encode_object_path;

pub fn public_url(bucket: &str, object: &str) -> String {
    format!(
        "https://storage.googleapis.com/{bucket}/{}",
        encode_object_path(object)
    )
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn a_public_url_keeps_the_slash_and_encodes_the_rest() {
        assert_eq!(
            public_url("my-bucket", "account/1/logo"),
            "https://storage.googleapis.com/my-bucket/account/1/logo"
        );
        assert_eq!(
            public_url("my-bucket", "a b/\u{e9}.png"),
            "https://storage.googleapis.com/my-bucket/a%20b/%C3%A9.png"
        );
    }
}
