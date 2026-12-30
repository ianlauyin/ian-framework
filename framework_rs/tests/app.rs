use std::net::SocketAddr;
use std::process::ExitCode;
use std::time::Duration;

use axum::Router;
use axum::extract::ConnectInfo;
use axum::routing::get;
use tokio::net::TcpListener;
use tokio::time::timeout;

use ian_framework_rs::app::run;
use ian_framework_rs::shutdown::ShutdownReceiver;

#[tokio::test]
async fn run_serves_each_server_until_shutdown() {
    let mut servers = Vec::new();
    let mut urls = Vec::new();
    for body in ["public", "ops"] {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        urls.push((format!("http://{}/", listener.local_addr().unwrap()), body));
        servers.push((listener, Router::new().route("/", get(move || async move { body }))));
    }
    let shutdown = ShutdownReceiver::new();
    let task = tokio::spawn(run(servers, shutdown.clone()));

    for (url, body) in urls {
        assert_eq!(reqwest::get(url).await.unwrap().text().await.unwrap(), body);
    }
    shutdown.trigger();
    let code = timeout(Duration::from_secs(5), task).await.unwrap().unwrap();
    assert_eq!(code, ExitCode::SUCCESS);
}

#[tokio::test]
async fn run_gives_the_peer_address_to_a_handler() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/", listener.local_addr().unwrap());
    let router = Router::new().route("/", get(|ConnectInfo(peer): ConnectInfo<SocketAddr>| async move { peer.ip().to_string() }));
    let shutdown = ShutdownReceiver::new();
    let task = tokio::spawn(run(vec![(listener, router)], shutdown.clone()));

    assert_eq!(reqwest::get(url).await.unwrap().text().await.unwrap(), "127.0.0.1");
    shutdown.trigger();
    let code = timeout(Duration::from_secs(5), task).await.unwrap().unwrap();
    assert_eq!(code, ExitCode::SUCCESS);
}
