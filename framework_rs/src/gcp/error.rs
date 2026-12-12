use google_cloud_gax::error::Error;

use crate::exception;
use crate::exception::Exception;

pub const API_FAILED: &str = "API_FAILED";
pub const AUTH_FAILED: &str = "AUTH_FAILED";
pub const CLIENT_BUILD_FAILED: &str = "CLIENT_BUILD_FAILED";
pub const PRECONDITION_FAILED: &str = "PRECONDITION_FAILED";
pub const RESOURCE_NOT_FOUND: &str = "RESOURCE_NOT_FOUND";
pub const SERVICE_UNAVAILABLE: &str = "SERVICE_UNAVAILABLE";
pub const TRANSPORT_FAILED: &str = "TRANSPORT_FAILED";

const RPC_NOT_FOUND: i32 = 5;
const RPC_PERMISSION_DENIED: i32 = 7;
const RPC_UNAUTHENTICATED: i32 = 16;
const RPC_DEADLINE_EXCEEDED: i32 = 4;
const RPC_RESOURCE_EXHAUSTED: i32 = 8;
const RPC_UNAVAILABLE: i32 = 14;
const RPC_FAILED_PRECONDITION: i32 = 9;

pub fn to_exception(message: &'static str, err: Error) -> Exception {
    exception!(code = error_code(&err), message, source = err)
}

pub fn error_code(err: &Error) -> &'static str {
    if err.is_authentication() {
        return AUTH_FAILED;
    }
    if let Some(status) = err.http_status_code() {
        return match status {
            401 | 403 => AUTH_FAILED,
            404 => RESOURCE_NOT_FOUND,
            412 => PRECONDITION_FAILED,
            408 | 429 | 500 | 502 | 503 | 504 => SERVICE_UNAVAILABLE,
            _ => API_FAILED,
        };
    }
    if let Some(status) = err.status() {
        return match status.code as i32 {
            RPC_UNAUTHENTICATED | RPC_PERMISSION_DENIED => AUTH_FAILED,
            RPC_NOT_FOUND => RESOURCE_NOT_FOUND,
            RPC_FAILED_PRECONDITION => PRECONDITION_FAILED,
            RPC_DEADLINE_EXCEEDED | RPC_RESOURCE_EXHAUSTED | RPC_UNAVAILABLE => SERVICE_UNAVAILABLE,
            _ => API_FAILED,
        };
    }
    if err.is_timeout()
        || err.is_transport()
        || err.is_connect()
        || err.is_io()
        || err.is_exhausted()
    {
        return TRANSPORT_FAILED;
    }
    API_FAILED
}

#[cfg(test)]
mod test {
    use super::*;
    use axum::body::Bytes;
    use axum::http::HeaderMap;
    use google_cloud_gax::error::rpc::Code;
    use google_cloud_gax::error::rpc::Status;

    fn http(status: u16) -> Error {
        Error::http(status, HeaderMap::default(), Bytes::default())
    }

    fn rpc(code: Code) -> Error {
        Error::service(Status::default().set_code(code))
    }

    #[test]
    fn an_http_status_gives_its_code() {
        for (status, code) in [
            (401, "AUTH_FAILED"),
            (403, "AUTH_FAILED"),
            (404, "RESOURCE_NOT_FOUND"),
            (408, "SERVICE_UNAVAILABLE"),
            (429, "SERVICE_UNAVAILABLE"),
            (500, "SERVICE_UNAVAILABLE"),
            (503, "SERVICE_UNAVAILABLE"),
            (400, "API_FAILED"),
            (412, "PRECONDITION_FAILED"),
        ] {
            assert_eq!(error_code(&http(status)), code, "status {status}");
        }
    }

    #[test]
    fn an_rpc_status_gives_its_code() {
        for (status, code) in [
            (Code::Unauthenticated, "AUTH_FAILED"),
            (Code::PermissionDenied, "AUTH_FAILED"),
            (Code::NotFound, "RESOURCE_NOT_FOUND"),
            (Code::DeadlineExceeded, "SERVICE_UNAVAILABLE"),
            (Code::ResourceExhausted, "SERVICE_UNAVAILABLE"),
            (Code::Unavailable, "SERVICE_UNAVAILABLE"),
            (Code::InvalidArgument, "API_FAILED"),
        ] {
            assert_eq!(error_code(&rpc(status)), code);
        }
    }

    #[test]
    fn a_network_failure_is_a_transport_error() {
        assert_eq!(error_code(&Error::timeout("slow")), "TRANSPORT_FAILED");
        assert_eq!(error_code(&Error::io("reset")), "TRANSPORT_FAILED");
        assert_eq!(error_code(&Error::deser("bad")), "API_FAILED");
    }
}
