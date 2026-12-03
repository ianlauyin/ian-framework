use std::sync::Arc;

use axum::body::to_bytes;
use axum::http::StatusCode;
use axum::http::header;
use axum::response::IntoResponse as _;
use axum::response::Response;

use ian_framework_rs::exception;
use ian_framework_rs::exception::Exception;
use ian_framework_rs::http::error_code;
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
            exception!(code = error_code::VALIDATION_ERROR, "name is blank"),
            StatusCode::BAD_REQUEST,
        ),
        (
            exception!(code = error_code::BAD_REQUEST, "bad query"),
            StatusCode::BAD_REQUEST,
        ),
        (
            exception!(code = error_code::UNAUTHORIZED, "unauthorized"),
            StatusCode::UNAUTHORIZED,
        ),
        (
            exception!(code = error_code::FORBIDDEN, "access denied"),
            StatusCode::FORBIDDEN,
        ),
        (
            exception!(code = error_code::NOT_FOUND, "job not found"),
            StatusCode::NOT_FOUND,
        ),
        (
            exception!(code = error_code::REQUEST_TIMEOUT, "request timed out"),
            StatusCode::REQUEST_TIMEOUT,
        ),
        (
            exception!(
                code = error_code::PAYLOAD_TOO_LARGE,
                "request body is too large",
            ),
            StatusCode::PAYLOAD_TOO_LARGE,
        ),
        (
            exception!(code = error_code::CONFLICT, "name is taken"),
            StatusCode::CONFLICT,
        ),
        (
            exception!(
                code = error_code::RANGE_NOT_SATISFIABLE,
                "range is not valid",
            ),
            StatusCode::RANGE_NOT_SATISFIABLE,
        ),
        (
            exception!(code = error_code::TOO_MANY_REQUESTS, "too many requests"),
            StatusCode::TOO_MANY_REQUESTS,
        ),
        (
            exception!(code = error_code::BAD_GATEWAY, "storage failed"),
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
        exception!(code = error_code::INTERNAL_ERROR, "db pool is empty"),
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
    let inner = exception!(code = error_code::VALIDATION_ERROR, "name is blank");
    let outer = exception!(code = "MY_CODE", "secret message", source = inner);
    let response = outer.into_response();
    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(message(response).await, "internal server error");

    let wrapped = exception!(
        code = "MY_CODE",
        "secret message",
        source = exception!(code = error_code::VALIDATION_ERROR, "x"),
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
    let response = exception!(code = error_code::BAD_REQUEST, "line\n\"x").into_response();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body = bytes(response).await;
    let value: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(value["message"], "line\n\"x");
    assert!(value.get("error").is_none());
    assert_eq!(value.as_object().unwrap().len(), 1);
}

#[cfg(feature = "db")]
#[tokio::test]
async fn from_db_error_maps_client_codes_without_exposing_db_details() {
    use ian_framework_rs::db;

    for (db_code, expected_code, expected_status, expected_message) in [
        (
            db::DB_NOT_FOUND,
            error_code::NOT_FOUND,
            StatusCode::NOT_FOUND,
            "not found",
        ),
        (
            db::DB_UNIQUE_VIOLATION,
            error_code::CONFLICT,
            StatusCode::CONFLICT,
            "conflict",
        ),
        (
            db::DB_FOREIGN_KEY_VIOLATION,
            error_code::CONFLICT,
            StatusCode::CONFLICT,
            "conflict",
        ),
        (
            db::DB_NOT_NULL_VIOLATION,
            error_code::BAD_REQUEST,
            StatusCode::BAD_REQUEST,
            "bad request",
        ),
        (
            db::DB_CHECK_VIOLATION,
            error_code::BAD_REQUEST,
            StatusCode::BAD_REQUEST,
            "bad request",
        ),
    ] {
        let db_err = db::DbError::new(exception!(code = db_code, "database detail"));
        let mapped = error_code::from_db_error(db_err);
        assert_eq!(mapped.code(), expected_code);
        assert_eq!(mapped.source_exception().unwrap().code(), db_code);

        let response = mapped.into_response();
        assert_eq!(response.status(), expected_status);
        assert_eq!(message(response).await, expected_message);
    }
}

#[cfg(feature = "db")]
#[tokio::test]
async fn from_db_error_maps_internal_db_codes_to_hidden_500() {
    use ian_framework_rs::db;

    for db_code in [
        db::DB_URL_INVALID,
        db::DB_CONNECT_FAILED,
        db::DB_MIGRATION_FAILED,
        db::DB_QUERY_FAILED,
        db::DB_INVALID_QUERY,
    ] {
        let db_err = db::DbError::new(exception!(code = db_code, "database detail"));
        let mapped = error_code::from_db_error(db_err);
        assert_eq!(mapped.code(), error_code::INTERNAL_ERROR);
        assert_eq!(mapped.source_exception().unwrap().code(), db_code);

        let response = mapped.into_response();
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(message(response).await, "internal server error");
    }
}

#[cfg(feature = "db")]
#[tokio::test]
async fn raw_db_error_codes_stay_hidden_500_without_from_db_error() {
    use ian_framework_rs::db;

    let response = exception!(code = db::DB_UNIQUE_VIOLATION, "database detail").into_response();
    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(message(response).await, "internal server error");
}
