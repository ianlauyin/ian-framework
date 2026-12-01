use std::future::Future;

use tokio::signal::unix::{SignalKind, signal};
use tokio::sync::watch;

use crate::logging::{LogEvent, record};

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
                Ok(()) = tokio::signal::ctrl_c() => {}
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
            let _ = signal.wait_for(|down| *down).await;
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
