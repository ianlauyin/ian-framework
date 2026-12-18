use std::time::Duration;

use crate::app_error;
use crate::app_error::AppError;
use crate::env;

pub const PROJECT_ID_INVALID: &str = "PROJECT_ID_INVALID";

const METADATA_PROJECT_URL: &str = "http://169.254.169.254/computeMetadata/v1/project/project-id";
const PROJECT_ENV: &str = "GOOGLE_CLOUD_PROJECT";
const METADATA_TIMEOUT: Duration = Duration::from_secs(2);
const METADATA_CONNECT_TIMEOUT: Duration = Duration::from_secs(1);
const METADATA_ATTEMPTS: u8 = 3;

pub async fn resolve_project_id() -> Result<Option<String>, AppError> {
    let project = match env::read_optional(PROJECT_ENV)? {
        Some(project) => project,
        None => match fetch_metadata_project_id().await {
            Some(project) => project,
            None => return Ok(None),
        },
    };
    let project = project.trim();
    if !is_valid_resource_id_segment(project) {
        return Err(app_error!(
            code = PROJECT_ID_INVALID,
            "the project id is empty or not valid",
        ));
    }
    Ok(Some(project.to_owned()))
}

pub fn is_valid_resource_id_segment(segment: &str) -> bool {
    !segment.is_empty()
        && segment
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
}

async fn fetch_metadata_project_id() -> Option<String> {
    let client = reqwest::Client::builder()
        .connect_timeout(METADATA_CONNECT_TIMEOUT)
        .timeout(METADATA_TIMEOUT)
        .build()
        .ok()?;
    for _ in 0..METADATA_ATTEMPTS {
        let request = client
            .get(METADATA_PROJECT_URL)
            .header("Metadata-Flavor", "Google");
        match request.send().await {
            Ok(response) if response.status().is_success() => {
                if let Ok(project) = response.text().await {
                    return Some(project);
                }
            }
            Ok(_) => {}
            Err(err) if err.is_connect() => return None,
            Err(_) => {}
        }
    }
    None
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn a_name_segment_has_only_safe_characters() {
        for good in ["my-project", "KEY_1", "a.b"] {
            assert!(is_valid_resource_id_segment(good));
        }
        for bad in ["", "a/b", "a b", "a:b", "k\u{e9}y"] {
            assert!(!is_valid_resource_id_segment(bad));
        }
    }
}
