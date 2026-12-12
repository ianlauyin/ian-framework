use std::sync;
use std::time::Duration;

use tokio::sync::Mutex;
use tokio::sync::Notify;
use tokio::task::JoinHandle;
use tokio::time::MissedTickBehavior;
use tokio::time::interval;
use tokio::time::sleep;

use crate::exception::Exception;
use crate::logging::LogEvent;
use crate::logging::log_shipper::LogShipper;
use crate::logging::mask::Masks;
use crate::shutdown::ShutdownReceiver;

mod installed;
mod log_buffer;
pub(crate) mod trace_event;

pub use installed::LOGGER_ALREADY_SET;
pub use log_buffer::CAPACITY;
pub use log_buffer::CAPACITY_WARN_NOTE;
pub use log_buffer::SHIP_CHUNK;

const SHIP_EVERY: Duration = Duration::from_secs(60);
const FLUSH_RETRY_EVERY: Duration = Duration::from_secs(1);
const FLUSH_RETRY_LIMIT: u8 = 3;

#[derive(Clone)]
pub struct Logger {
    inner: sync::Arc<Inner>,
}

impl Logger {
    pub fn new(
        shipper: impl LogShipper + 'static,
        mask_patterns: Vec<String>,
    ) -> Result<Self, Exception> {
        Ok(Self {
            inner: sync::Arc::new(Inner {
                shipper: Box::new(shipper),
                masks: Masks::new(&mask_patterns)?,
                buffer: sync::Mutex::new(log_buffer::LogBuffer::new()),
                shipping: Mutex::new(()),
                chunk_ready: Notify::new(),
            }),
        })
    }

    pub fn init(logger: Logger) -> Result<(), Exception> {
        installed::set(logger)
    }

    pub fn get() -> Option<&'static Logger> {
        installed::get()
    }

    pub fn record(&self, mut event: LogEvent) {
        self.inner.masks.mask_event(&mut event);
        let mut buffer = self.lock_buffer();
        buffer.push(event);
        if buffer.len() == SHIP_CHUNK {
            self.inner.chunk_ready.notify_one();
        }
    }

    pub async fn direct_send(mut events: Vec<LogEvent>) -> Result<(), Exception> {
        let Some(logger) = Logger::get() else {
            events.iter().for_each(trace_event::trace_event);
            return Ok(());
        };
        for event in &mut events {
            logger.inner.masks.mask_event(event);
        }
        logger.inner.shipper.ship(&events).await
    }

    pub fn spawn_ship_loop(&self, shutdown: ShutdownReceiver) -> JoinHandle<()> {
        let logger = self.clone();
        tokio::spawn(async move {
            let mut ticker = interval(SHIP_EVERY);
            ticker.set_missed_tick_behavior(MissedTickBehavior::Skip);
            let stop = shutdown.wait();
            tokio::pin!(stop);
            loop {
                tokio::select! {
                    biased;
                    () = &mut stop => break,
                    _ = ticker.tick() => logger.send_all().await,
                    () = logger.inner.chunk_ready.notified() => logger.send_all().await,
                }
            }
            logger.flush().await;
        })
    }

    fn lock_buffer(&self) -> sync::MutexGuard<'_, log_buffer::LogBuffer> {
        self.inner
            .buffer
            .lock()
            .unwrap_or_else(sync::PoisonError::into_inner)
    }

    #[doc(hidden)]
    pub fn buffered_len(&self) -> usize {
        self.lock_buffer().len()
    }

    #[doc(hidden)]
    pub fn buffered_events(&self) -> Vec<LogEvent> {
        self.lock_buffer().events.iter().cloned().collect()
    }

    #[doc(hidden)]
    pub async fn send_buffer(&self) -> Result<usize, Exception> {
        let _shipping = self.inner.shipping.lock().await;
        let batch = self.lock_buffer().take_chunk(SHIP_CHUNK);
        if batch.is_empty() {
            return Ok(0);
        }
        let sent = batch.len();
        if let Err(error) = self.inner.shipper.ship(&batch).await {
            self.lock_buffer().restore(batch);
            return Err(error);
        }
        self.lock_buffer().shipped();
        Ok(sent)
    }

    pub async fn send_all(&self) {
        while self.send_buffer().await.is_ok_and(|sent| sent > 0) {}
    }

    async fn flush(&self) {
        let mut failed = 0_u8;
        loop {
            match self.send_buffer().await {
                Ok(0) => return,
                Ok(_) => {}
                Err(_) => {
                    failed += 1;
                    if failed >= FLUSH_RETRY_LIMIT {
                        let buffered = self.buffered_len();
                        if buffered > 0 {
                            tracing::error!(
                                buffered,
                                "cannot flush buffered log events before shutdown"
                            );
                        }
                        return;
                    }
                    sleep(FLUSH_RETRY_EVERY).await;
                }
            }
        }
    }
}

struct Inner {
    shipper: Box<dyn LogShipper>,
    masks: Masks,
    buffer: sync::Mutex<log_buffer::LogBuffer>,
    shipping: Mutex<()>,
    chunk_ready: Notify,
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::logging::test::default_mask_patterns;
    use crate::logging::test::http_shipper;
    use crate::logging::test::logger;
    use std::pin::Pin;

    struct MemoryShipper {
        shipped: sync::Arc<sync::Mutex<Vec<LogEvent>>>,
    }

    impl LogShipper for MemoryShipper {
        fn ship<'a>(
            &'a self,
            events: &'a [LogEvent],
        ) -> Pin<Box<dyn Future<Output = Result<(), Exception>> + Send + 'a>> {
            Box::pin(async move {
                self.shipped.lock().unwrap().extend_from_slice(events);
                Ok(())
            })
        }
    }

    fn buffered() -> Logger {
        logger(http_shipper("api", "https://logs.example"))
    }

    #[tokio::test]
    async fn a_project_shipper_gets_the_masked_batch() {
        let shipped = sync::Arc::new(sync::Mutex::new(Vec::new()));
        let shipper = Logger::new(
            MemoryShipper {
                shipped: sync::Arc::clone(&shipped),
            },
            default_mask_patterns(),
        )
        .unwrap();
        shipper.record(LogEvent::info("one").with_extra("password", "hunter2"));
        shipper.record(LogEvent::info("two"));
        assert_eq!(shipper.send_buffer().await.unwrap(), 2);
        assert_eq!(shipper.buffered_len(), 0);
        let shipped = shipped.lock().unwrap();
        assert_eq!(shipped.len(), 2);
        assert_eq!(shipped[0].action, "one");
        assert_eq!(shipped[0].extra["password"], "***");
        assert_eq!(shipped[1].action, "two");
    }

    #[test]
    fn record_keeps_the_event_and_omits_scope_keys() {
        let shipper = buffered();
        let mut event = LogEvent::info(format!("GET /{}", "p".repeat(3000)));
        event.id = "i".repeat(200);
        event
            .context
            .insert("user_agent".to_owned(), "é".repeat(2000).into());
        let stored_copy = event.clone();
        shipper.record(event);
        let stored = shipper.buffered_events().remove(0);
        assert_eq!(stored.action, stored_copy.action);
        assert_eq!(stored.id, stored_copy.id);
        assert_eq!(stored.context, stored_copy.context);
        let value: serde_json::Value = serde_json::to_value(&stored).unwrap();
        assert!(value.get("app").is_none());
        assert!(value.get("project").is_none());
    }

    #[tokio::test]
    async fn empty_buffer_does_not_post() {
        let shipper = logger(http_shipper("api", "http://127.0.0.1:9"));
        assert_eq!(shipper.send_buffer().await.unwrap(), 0);
        assert_eq!(shipper.buffered_len(), 0);
    }
}
