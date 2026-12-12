use std::sync::Arc;

use axum::body::Body;
use axum::http::HeaderValue;
use axum::http::StatusCode;
use axum::http::header;
use axum::response::IntoResponse;
use axum::response::Response;

use crate::exception::Exception;

pub const VALIDATION_ERROR: &str = "VALIDATION_ERROR";
pub const BAD_REQUEST: &str = "BAD_REQUEST";
pub const UNAUTHORIZED: &str = "UNAUTHORIZED";
pub const FORBIDDEN: &str = "FORBIDDEN";
pub const NOT_FOUND: &str = "NOT_FOUND";
pub const REQUEST_TIMEOUT: &str = "REQUEST_TIMEOUT";
pub const CONFLICT: &str = "CONFLICT";
pub const PAYLOAD_TOO_LARGE: &str = "PAYLOAD_TOO_LARGE";
pub const RANGE_NOT_SATISFIABLE: &str = "RANGE_NOT_SATISFIABLE";
pub const TOO_MANY_REQUESTS: &str = "TOO_MANY_REQUESTS";
pub const INTERNAL_ERROR: &str = "INTERNAL_ERROR";
pub const BAD_GATEWAY: &str = "BAD_GATEWAY";

impl IntoResponse for Exception {
    fn into_response(self) -> Response {
        let status = match self.code() {
            VALIDATION_ERROR | BAD_REQUEST => Some(StatusCode::BAD_REQUEST),
            UNAUTHORIZED => Some(StatusCode::UNAUTHORIZED),
            FORBIDDEN => Some(StatusCode::FORBIDDEN),
            NOT_FOUND => Some(StatusCode::NOT_FOUND),
            REQUEST_TIMEOUT => Some(StatusCode::REQUEST_TIMEOUT),
            CONFLICT => Some(StatusCode::CONFLICT),
            PAYLOAD_TOO_LARGE => Some(StatusCode::PAYLOAD_TOO_LARGE),
            RANGE_NOT_SATISFIABLE => Some(StatusCode::RANGE_NOT_SATISFIABLE),
            TOO_MANY_REQUESTS => Some(StatusCode::TOO_MANY_REQUESTS),
            BAD_GATEWAY => Some(StatusCode::BAD_GATEWAY),
            _ => None,
        };
        let mut response = match status {
            Some(status) => error_response(status, self.message()),
            None => error_response(StatusCode::INTERNAL_SERVER_ERROR, "internal server error"),
        };
        response.extensions_mut().insert(Arc::new(self));
        response
    }
}

fn error_response(code: StatusCode, message: impl Into<String>) -> Response {
    let body = serde_json::json!({
        "message": message.into(),
    })
    .to_string();
    (
        code,
        [(
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/json"),
        )],
        Body::from(body),
    )
        .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exception;
    use axum::body::to_bytes;

    async fn bytes(response: Response) -> Vec<u8> {
        to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap()
            .to_vec()
    }

    async fn message(response: Response) -> String {
        let body = bytes(response).await;
        let value: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert!(value.get("error").is_none());
        assert_eq!(value.as_object().unwrap().len(), 1);
        value["message"].as_str().unwrap().to_owned()
    }

    #[tokio::test]
    async fn a_well_known_code_gives_its_status_and_message() {
        for (error, status) in [
            (
                exception!(code = VALIDATION_ERROR, "name is blank"),
                StatusCode::BAD_REQUEST,
            ),
            (
                exception!(code = BAD_REQUEST, "bad query"),
                StatusCode::BAD_REQUEST,
            ),
            (
                exception!(code = UNAUTHORIZED, "unauthorized"),
                StatusCode::UNAUTHORIZED,
            ),
            (
                exception!(code = FORBIDDEN, "access denied"),
                StatusCode::FORBIDDEN,
            ),
            (
                exception!(code = NOT_FOUND, "job not found"),
                StatusCode::NOT_FOUND,
            ),
            (
                exception!(code = REQUEST_TIMEOUT, "request timed out"),
                StatusCode::REQUEST_TIMEOUT,
            ),
            (
                exception!(code = PAYLOAD_TOO_LARGE, "request body is too large",),
                StatusCode::PAYLOAD_TOO_LARGE,
            ),
            (
                exception!(code = CONFLICT, "name is taken"),
                StatusCode::CONFLICT,
            ),
            (
                exception!(code = RANGE_NOT_SATISFIABLE, "range is not valid",),
                StatusCode::RANGE_NOT_SATISFIABLE,
            ),
            (
                exception!(code = TOO_MANY_REQUESTS, "too many requests"),
                StatusCode::TOO_MANY_REQUESTS,
            ),
            (
                exception!(code = BAD_GATEWAY, "storage failed"),
                StatusCode::BAD_GATEWAY,
            ),
        ] {
            let text = error.message().to_owned();
            let response = error.into_response();
            assert_eq!(response.status(), status);
            assert_eq!(
                response
                    .headers()
                    .get(header::CONTENT_TYPE)
                    .unwrap()
                    .to_str()
                    .unwrap(),
                "application/json"
            );
            assert_eq!(message(response).await, text);
        }
    }

    #[tokio::test]
    async fn an_internal_or_different_code_is_a_hidden_500() {
        for error in [
            exception!(code = INTERNAL_ERROR, "db pool is empty"),
            exception!(code = "MY_CODE", "db down"),
            exception!(code = "RESOURCE_NOT_FOUND", "secret detail"),
            exception!(code = "EXTERNAL_ERROR", "external"),
        ] {
            let response = error.into_response();
            assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
            assert_eq!(message(response).await, "internal server error");
        }
    }

    #[tokio::test]
    async fn only_the_code_of_the_top_exception_counts() {
        let inner = exception!(code = VALIDATION_ERROR, "name is blank");
        let outer = exception!(code = "MY_CODE", "secret message", source = inner);
        let response = outer.into_response();
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(message(response).await, "internal server error");

        let wrapped = exception!(
            code = "MY_CODE",
            "secret message",
            source = exception!(code = VALIDATION_ERROR, "x"),
        );
        let response = wrapped.into_response();
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(message(response).await, "internal server error");
    }

    #[tokio::test]
    async fn the_exception_goes_to_an_extension_and_not_to_the_body() {
        let error = exception!(
            code = "MY_CODE",
            "db down",
            source = exception!(code = "DB_ERROR", "secret detail"),
        );
        let response = error.into_response();
        let exception = response.extensions().get::<Arc<Exception>>().unwrap();
        assert_eq!(exception.code(), "MY_CODE");
        assert_eq!(
            exception.source_exception().unwrap().message(),
            "secret detail"
        );
        let body = String::from_utf8(bytes(response).await).unwrap();
        assert!(!body.contains("db down"));
        assert!(!body.contains("secret detail"));
    }

    #[tokio::test]
    async fn into_response_encodes_json_strings() {
        let response = exception!(code = BAD_REQUEST, "line\n\"x").into_response();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let body = bytes(response).await;
        let value: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(value["message"], "line\n\"x");
        assert!(value.get("error").is_none());
        assert_eq!(value.as_object().unwrap().len(), 1);
    }
}
