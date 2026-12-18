use std::process::ExitCode;

use axum::Router;
use tokio::net::TcpListener;
use tokio::task::JoinSet;

use crate::app_error;
use crate::logging::LogEvent;
use crate::logging::ServerLogger;
use crate::logging::record_event;
use crate::shutdown::ShutdownSignal;

pub const STARTUP_FAILED: &str = "STARTUP/failed";
pub const STARTUP_LISTENING: &str = "STARTUP/listening";
pub const SERVER_STOPPED: &str = "SERVER_STOPPED";

pub async fn serve_until_shutdown(
    servers: Vec<(TcpListener, Router)>,
    shutdown: ShutdownSignal,
) -> ExitCode {
    let addrs: Vec<String> = servers
        .iter()
        .filter_map(|(listener, _)| listener.local_addr().ok())
        .map(|addr| addr.to_string())
        .collect();
    record_event(LogEvent::info(STARTUP_LISTENING).with_context("addr", addrs.join(",")));
    let ship_task =
        ServerLogger::global().map(|logger| logger.spawn_log_delivery_loop(shutdown.clone()));

    let mut tasks = JoinSet::new();
    for (listener, router) in servers {
        tasks.spawn(
            axum::serve(listener, router)
                .with_graceful_shutdown(shutdown.wait_for_shutdown())
                .into_future(),
        );
    }
    let mut code = ExitCode::SUCCESS;
    while let Some(result) = tasks.join_next().await {
        shutdown.request_shutdown();
        let error = match result {
            Ok(Ok(())) => continue,
            Ok(Err(err)) => app_error!(code = SERVER_STOPPED, "server stopped", source = err),
            Err(err) => app_error!(code = SERVER_STOPPED, "server stopped", source = err),
        };
        record_event(LogEvent::error_from_error("SERVER/stopped", &error));
        code = ExitCode::from(1);
    }

    shutdown.request_shutdown();
    if let Some(ship_task) = ship_task
        && let Err(err) = ship_task.await
    {
        tracing::error!(error = %err, "log ship loop stopped");
    }
    code
}

#[cfg(test)]
mod test {
    use super::*;
    use std::time::Duration;
    use tokio::time::timeout;

    #[tokio::test]
    async fn run_with_no_server_stops_at_once() {
        let shutdown = ShutdownSignal::new();
        let code = timeout(
            Duration::from_secs(5),
            serve_until_shutdown(Vec::new(), shutdown.clone()),
        )
        .await
        .unwrap();
        assert_eq!(code, ExitCode::SUCCESS);
        assert!(shutdown.is_shutdown_requested());
    }
}
