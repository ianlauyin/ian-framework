use tokio::signal::ctrl_c;
use tokio::signal::unix::SignalKind;
use tokio::signal::unix::signal;
use tokio::sync::watch;

use crate::logging::LogEvent;
use crate::logging::record_event;

#[derive(Clone, Debug)]
pub struct ShutdownSignal {
    signal: watch::Sender<bool>,
}

impl ShutdownSignal {
    pub fn new() -> Self {
        let (signal_tx, _) = watch::channel(false);
        let receiver = Self { signal: signal_tx };
        let listener = receiver.clone();
        tokio::spawn(async move {
            let mut sigterm = signal(SignalKind::terminate()).ok();
            tokio::select! {
                Ok(()) = ctrl_c() => {}
                Some(()) = async { sigterm.as_mut()?.recv().await } => {}
                else => {
                    tracing::error!("cannot listen for a shutdown signal");
                    return;
                }
            }
            listener.request_shutdown();
        });
        receiver
    }

    pub fn wait_for_shutdown(&self) -> impl Future<Output = ()> + Send + 'static {
        let mut signal = self.signal.subscribe();
        async move {
            let _ = signal.wait_for(|down| *down).await;
        }
    }

    pub fn is_shutdown_requested(&self) -> bool {
        *self.signal.borrow()
    }

    pub fn request_shutdown(&self) {
        self.signal.send_if_modified(|down| {
            if *down {
                return false;
            }
            record_event(LogEvent::info("SHUTDOWN/started"));
            *down = true;
            true
        });
    }
}

impl Default for ShutdownSignal {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use std::time::Duration;
    use tokio::time::timeout;

    async fn resolves(wait_for_shutdown: impl Future<Output = ()>) -> bool {
        timeout(Duration::from_millis(100), wait_for_shutdown)
            .await
            .is_ok()
    }

    #[tokio::test]
    async fn wait_resolves_for_every_clone_after_trigger() {
        let shutdown = ShutdownSignal::new();
        let before = shutdown.wait_for_shutdown();
        let clone = shutdown.clone();
        assert!(!shutdown.is_shutdown_requested());
        assert!(!resolves(shutdown.wait_for_shutdown()).await);
        clone.request_shutdown();
        assert!(shutdown.is_shutdown_requested());
        assert!(clone.is_shutdown_requested());
        assert!(resolves(before).await);
        assert!(resolves(shutdown.wait_for_shutdown()).await);
        let late = shutdown.clone();
        assert!(resolves(late.wait_for_shutdown()).await);
        clone.request_shutdown();
        assert!(shutdown.is_shutdown_requested());
    }

    #[tokio::test]
    async fn wait_works_as_a_graceful_shutdown_future() {
        let shutdown = ShutdownSignal::new();
        let task = tokio::spawn(shutdown.wait_for_shutdown());
        shutdown.request_shutdown();
        assert!(resolves(async { task.await.unwrap() }).await);
    }
}
