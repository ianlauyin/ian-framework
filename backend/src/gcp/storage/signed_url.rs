use std::collections::BTreeMap;
use std::time::Duration;

use chrono::DateTime;
use chrono::Utc;
use google_cloud_auth::credentials;
use google_cloud_auth::signer::Signer;
use sha2::Digest as _;
use sha2::Sha256;

use crate::app_error;
use crate::app_error::AppError;

pub const ATTACHMENT_FILENAME_EMPTY: &str = "ATTACHMENT_FILENAME_EMPTY";
pub const SIGNER_EMAIL_INVALID: &str = "SIGNER_EMAIL_INVALID";
pub const URL_SIGNER_BUILD_FAILED: &str = "URL_SIGNER_BUILD_FAILED";
pub const SIGNED_URL_LIFETIME_TOO_LONG: &str = "SIGNED_URL_LIFETIME_TOO_LONG";
pub const SIGNED_URL_LIFETIME_TOO_SHORT: &str = "SIGNED_URL_LIFETIME_TOO_SHORT";
const MAX_SIGNED_URL_SECONDS: u64 = 604_800;
const HEX: &[u8; 16] = b"0123456789ABCDEF";

pub fn validate_signed_url_lifetime(expires_in: Duration) -> Result<Duration, AppError> {
    let seconds = expires_in.as_secs();
    if seconds == 0 {
        return Err(app_error!(
            code = SIGNED_URL_LIFETIME_TOO_SHORT,
            "signed URL lifetime must be at least 1 second",
        ));
    }
    if seconds > MAX_SIGNED_URL_SECONDS {
        return Err(app_error!(
            code = SIGNED_URL_LIFETIME_TOO_LONG,
            "signed URL lifetime must be at most 604800 seconds",
        ));
    }
    Ok(Duration::from_secs(seconds))
}

pub fn attachment_content_disposition(filename: &str) -> Result<String, AppError> {
    if filename.is_empty() {
        return Err(app_error!(
            code = ATTACHMENT_FILENAME_EMPTY,
            "attachment filename is empty",
        ));
    }
    let fallback: String = filename
        .chars()
        .map(|ch| {
            if ch.is_ascii() && !ch.is_ascii_control() && ch != '"' && ch != '\\' {
                ch
            } else {
                '_'
            }
        })
        .collect();
    Ok(format!(
        "attachment; filename=\"{fallback}\"; filename*=UTF-8''{}",
        percent_encode(filename)
    ))
}

pub struct GetUrlSigningInput {
    pub string_to_sign: String,
    pub url: String,
}

pub fn build_get_url_signing_input(
    bucket: &str,
    object: &str,
    client_email: &str,
    expires_secs: u64,
    now: DateTime<Utc>,
    disposition: Option<&str>,
) -> GetUrlSigningInput {
    let stamp = now.format("%Y%m%dT%H%M%SZ").to_string();
    let day = now.format("%Y%m%d").to_string();
    let scope = format!("{day}/auto/storage/goog4_request");
    let credential = format!("{client_email}/{scope}");
    let mut params = BTreeMap::new();
    params.insert("X-Goog-Algorithm", "GOOG4-RSA-SHA256".to_owned());
    params.insert("X-Goog-Credential", credential);
    params.insert("X-Goog-Date", stamp.clone());
    params.insert("X-Goog-Expires", expires_secs.to_string());
    params.insert("X-Goog-SignedHeaders", "host".to_owned());
    if let Some(disposition) = disposition {
        params.insert("response-content-disposition", disposition.to_owned());
    }
    let query = canonical_query(&params);
    let path = format!("/{bucket}/{}", encode_object_path(object));
    let request =
        format!("GET\n{path}\n{query}\nhost:storage.googleapis.com\n\nhost\nUNSIGNED-PAYLOAD");
    let hash = hex::encode(Sha256::digest(request.as_bytes()));
    GetUrlSigningInput {
        string_to_sign: format!("GOOG4-RSA-SHA256\n{stamp}\n{scope}\n{hash}"),
        url: format!("https://storage.googleapis.com{path}?{query}"),
    }
}

pub fn percent_encode(segment: &str) -> String {
    encode(segment, false)
}

pub fn encode_object_path(object: &str) -> String {
    encode(object, true)
}

pub fn build_signer(signer_email: Option<&str>) -> Result<Signer, AppError> {
    let build_failed = |err| {
        app_error!(
            code = URL_SIGNER_BUILD_FAILED,
            "cannot build the URL signer",
            source = err,
        )
    };
    let Some(email) = signer_email else {
        return credentials::Builder::default()
            .build_signer()
            .map_err(build_failed);
    };
    if !email.contains('@') || email.contains(char::is_whitespace) {
        return Err(app_error!(
            code = SIGNER_EMAIL_INVALID,
            "signer email is not a service account email",
        ));
    }
    let source = credentials::Builder::default()
        .build()
        .map_err(build_failed)?;
    credentials::impersonated::Builder::from_source_credentials(source)
        .with_target_principal(email)
        .build_signer()
        .map_err(build_failed)
}

fn canonical_query(params: &BTreeMap<&str, String>) -> String {
    params
        .iter()
        .map(|(key, value)| format!("{}={}", percent_encode(key), percent_encode(value)))
        .collect::<Vec<_>>()
        .join("&")
}

fn encode(segment: &str, keep_slash: bool) -> String {
    let mut out = String::with_capacity(segment.len());
    for byte in segment.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                out.push(byte as char);
            }
            b'/' if keep_slash => out.push('/'),
            _ => {
                out.push('%');
                // ian-project-lint-ignore no-panic-prone-operations: a value of 4 bits is an index of the 16 bytes of `HEX`
                out.push(HEX[(byte >> 4) as usize] as char);
                // ian-project-lint-ignore no-panic-prone-operations: a value of 4 bits is an index of the 16 bytes of `HEX`
                out.push(HEX[(byte & 0x0f) as usize] as char);
            }
        }
    }
    out
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn a_lifetime_is_between_one_second_and_seven_days() {
        validate_signed_url_lifetime(Duration::ZERO).unwrap_err();
        validate_signed_url_lifetime(Duration::from_millis(999)).unwrap_err();
        assert_eq!(
            validate_signed_url_lifetime(Duration::from_secs(1)).unwrap(),
            Duration::from_secs(1)
        );
        validate_signed_url_lifetime(Duration::from_hours(168)).unwrap();
        validate_signed_url_lifetime(Duration::from_secs(604_801)).unwrap_err();
    }

    #[test]
    fn a_disposition_has_an_ascii_fallback_and_an_encoded_name() {
        assert_eq!(
            attachment_content_disposition("a\"b\u{e9}.txt").unwrap(),
            "attachment; filename=\"a_b_.txt\"; filename*=UTF-8''a%22b%C3%A9.txt"
        );
    }

    #[test]
    fn an_empty_filename_is_refused() {
        attachment_content_disposition("").unwrap_err();
    }

    fn fixed_stamp() -> DateTime<Utc> {
        DateTime::parse_from_rfc3339("2026-11-15T15:35:00Z")
            .unwrap()
            .with_timezone(&Utc)
    }

    #[test]
    fn an_attachment_query_encodes_the_asterisk() {
        let now = DateTime::parse_from_rfc3339("2026-11-15T15:35:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let disposition = attachment_content_disposition("a.jpg").unwrap();
        let signed = build_get_url_signing_input(
            "bucket",
            "dir/a b.jpg",
            "signer@example.com",
            3600,
            now,
            Some(&disposition),
        );
        let query = "X-Goog-Algorithm=GOOG4-RSA-SHA256&X-Goog-Credential=signer%40example.com%2F20261115%2Fauto%2Fstorage%2Fgoog4_request&X-Goog-Date=20261115T153500Z&X-Goog-Expires=3600&X-Goog-SignedHeaders=host&response-content-disposition=attachment%3B%20filename%3D%22a.jpg%22%3B%20filename%2A%3DUTF-8%27%27a.jpg";
        assert_eq!(
            signed.url,
            format!("https://storage.googleapis.com/bucket/dir/a%20b.jpg?{query}")
        );
        assert_eq!(
            signed.string_to_sign,
            "GOOG4-RSA-SHA256\n20261115T153500Z\n20261115/auto/storage/goog4_request\n5c4a83737843acbbd16a935468365dc13dbe8b3dda138b6d3b5fdc3cbb97a2ae"
        );
        assert!(!signed.url.contains("filename*"));
    }

    #[test]
    fn a_percent_in_the_disposition_is_encoded_again() {
        let disposition = attachment_content_disposition("a\"b\u{e9}.txt").unwrap();
        let signed = build_get_url_signing_input(
            "bucket",
            "o",
            "signer@example.com",
            1,
            fixed_stamp(),
            Some(&disposition),
        );
        assert!(
            signed
                .url
                .contains("filename%2A%3DUTF-8%27%27a%2522b%25C3%25A9.txt")
        );
    }

    #[test]
    fn a_preview_url_has_no_disposition() {
        let signed = build_get_url_signing_input(
            "bucket",
            "o",
            "signer@example.com",
            1,
            fixed_stamp(),
            None,
        );
        assert!(!signed.url.contains("response-content-disposition"));
        assert!(signed.url.contains("X-Goog-SignedHeaders=host"));
    }

    #[test]
    fn only_the_unreserved_characters_stay() {
        assert_eq!(percent_encode("aZ09-._~"), "aZ09-._~");
        assert_eq!(percent_encode("a b/\u{e9}"), "a%20b%2F%C3%A9");
    }

    #[test]
    fn a_query_value_encodes_an_asterisk() {
        assert_eq!(percent_encode("*"), "%2A");
        let disposition = attachment_content_disposition("a*.txt").unwrap();
        let signed = build_get_url_signing_input(
            "bucket",
            "o",
            "signer@example.com",
            1,
            fixed_stamp(),
            Some(&disposition),
        );
        assert!(signed.url.contains("a%252A.txt"));
        assert!(!signed.url.contains("a*.txt"));
    }

    #[test]
    fn a_path_keeps_a_slash_and_encodes_other_bytes() {
        assert_eq!(
            encode_object_path("dir/\u{4e16}/a~b.jpg"),
            "dir/%E4%B8%96/a~b.jpg"
        );
    }
}
