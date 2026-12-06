use std::error::Error as _;
use std::net::TcpListener;

use ian_framework_rs::logging::{HttpLogShipper, LogEvent, LogShipper as _};

#[test]
fn invalid_post_api_key_returns_an_exception() {
    let err = HttpLogShipper::new("api", "https://logs.example".to_owned(), "log\u{7f}key")
        .err()
        .unwrap();
    assert_eq!(err.code(), "API_KEY_HEADER_INVALID");
    assert!(err.message().contains("not a valid header value"));
    assert!(!format!("{err:?}").contains("log\u{7f}key"));
}

#[tokio::test]
async fn a_ship_error_does_not_hold_the_request_url() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    drop(listener);
    let endpoint = format!("http://127.0.0.1:{port}/hook?token=ship-secret");
    let shipper = HttpLogShipper::new("api", endpoint, "log-post-key").unwrap();
    let err = shipper.ship(&[LogEvent::info("ping")]).await.unwrap_err();
    let mut text = err.to_string();
    let mut source = err.source();
    while let Some(node) = source {
        text.push('\n');
        text.push_str(&node.to_string());
        source = node.source();
    }
    assert!(
        !text.contains("ship-secret"),
        "the ship error holds the request URL: {text}"
    );
}

#[test]
fn debug_hides_the_post_api_key() {
    let debug = format!(
        "{:?}",
        HttpLogShipper::new("api", "https://logs.example".to_owned(), "log-post-key").unwrap()
    );
    assert!(!debug.contains("log-post-key"));
    assert!(debug.contains("post_api_key: \"***\""));
}
