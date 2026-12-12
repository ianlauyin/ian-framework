use std::error::Error as _;
use std::net::TcpListener;

use ian_framework_rs::logging::HttpLogShipper;
use ian_framework_rs::logging::LogEvent;
use ian_framework_rs::logging::LogShipper as _;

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
