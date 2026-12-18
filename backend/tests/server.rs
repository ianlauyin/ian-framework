use std::process::ExitCode;
use std::time::Duration;

use axum::Router;
use axum::routing::get;
use tokio::net::TcpListener;
use tokio::time::timeout;

use ian_framework_backend::server::serve_until_shutdown;
use ian_framework_backend::shutdown::ShutdownSignal;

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
    let shutdown = ShutdownSignal::new();
    let task = tokio::spawn(serve_until_shutdown(servers, shutdown.clone()));

    for (url, body) in urls {
        assert_eq!(reqwest::get(url).await.unwrap().text().await.unwrap(), body);
    }
    shutdown.request_shutdown();
    let code = timeout(Duration::from_secs(5), task)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(code, ExitCode::SUCCESS);
}
