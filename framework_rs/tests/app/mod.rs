use std::process::ExitCode;
use std::time::Duration;

use axum::Router;
use axum::routing::get;
use tokio::net::TcpListener;
use tokio::time::timeout;

use ian_framework_rs::app::*;
use ian_framework_rs::shutdown::ShutdownReceiver;

#[tokio::test]
async fn run_serves_each_server_until_shutdown() {
    let mut servers = Vec::new();
    let mut urls = Vec::new();
    for body in ["public", "ops"] {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        urls.push((format!("http://{}/", listener.local_addr().unwrap()), body));
        servers.push((
            listener,
            Router::new().route("/", get(move || async move { body })),
        ));
    }
    let shutdown = ShutdownReceiver::new();
    let task = tokio::spawn(run(servers, shutdown.clone()));

    for (url, body) in urls {
        assert_eq!(reqwest::get(url).await.unwrap().text().await.unwrap(), body);
    }
    shutdown.trigger();
    let code = timeout(Duration::from_secs(5), task)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(code, ExitCode::SUCCESS);
}

#[tokio::test]
async fn run_with_no_server_stops_at_once() {
    let shutdown = ShutdownReceiver::new();
    let code = timeout(Duration::from_secs(5), run(Vec::new(), shutdown.clone()))
        .await
        .unwrap();
    assert_eq!(code, ExitCode::SUCCESS);
    assert!(shutdown.is_shutdown());
}
