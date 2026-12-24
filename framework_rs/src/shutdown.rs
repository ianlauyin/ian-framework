use tokio::signal::ctrl_c;
use tokio::signal::unix::SignalKind;
use tokio::signal::unix::signal;
use tokio::sync::watch;

use crate::logging::LogEvent;
use crate::logging::record;

#[derive(Clone, Debug)]
pub struct ShutdownReceiver {
    signal: watch::Sender<bool>,
}

impl ShutdownReceiver {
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
            listener.trigger();
        });
        receiver
    }

    pub fn wait(&self) -> impl Future<Output = ()> + Send + 'static {
        let mut signal = self.signal.subscribe();
        async move {
            let _: Result<_, _> = signal.wait_for(|down| *down).await;
        }
    }

    pub fn is_shutdown(&self) -> bool {
        *self.signal.borrow()
    }

    pub fn trigger(&self) {
        self.signal.send_if_modified(|down| {
            if *down {
                return false;
            }
            record(LogEvent::info("SHUTDOWN/started"));
            *down = true;
            true
        });
    }
}

impl Default for ShutdownReceiver {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    use std::time::Duration;
    use tokio::time::timeout;

    async fn resolves(wait: impl Future<Output = ()>) -> bool {
        timeout(Duration::from_millis(100), wait).await.is_ok()
    }

    #[tokio::test]
    async fn wait_resolves_for_every_clone_after_trigger() {
        let shutdown = ShutdownReceiver::new();
        let before = shutdown.wait();
        let clone = shutdown.clone();
        assert!(!shutdown.is_shutdown());
        assert!(!resolves(shutdown.wait()).await);
        clone.trigger();
        assert!(shutdown.is_shutdown());
        assert!(clone.is_shutdown());
        assert!(resolves(before).await);
        assert!(resolves(shutdown.wait()).await);
        let late = shutdown.clone();
        assert!(resolves(late.wait()).await);
        clone.trigger();
        assert!(shutdown.is_shutdown());
    }

    #[tokio::test]
    async fn wait_works_as_a_graceful_shutdown_future() {
        let shutdown = ShutdownReceiver::new();
        let task = tokio::spawn(shutdown.wait());
        shutdown.trigger();
        assert!(resolves(async { task.await.unwrap() }).await);
    }
}
