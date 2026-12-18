use std::convert::Infallible;
use std::time::Duration;

use axum::response::sse::Event;
use axum::response::sse::KeepAlive;
use axum::response::sse::Sse;
use futures_util::stream::Stream;
use futures_util::stream::unfold;
use serde::Serialize;
use tokio::sync::broadcast;
use tokio::sync::broadcast::error::RecvError;

use crate::shutdown::ShutdownSignal;

// ian-project-lint-ignore app-error-result-type: the `Sse` of axum takes a stream of `Result`
pub fn sse_from_broadcast_receiver<T>(
    receiver: broadcast::Receiver<T>,
    shutdown: ShutdownSignal,
    keep_alive: Duration,
) -> Sse<impl Stream<Item = Result<Event, Infallible>> + Send + 'static>
where
    T: Clone + Serialize + Send + 'static,
{
    let stream = unfold(
        (receiver, shutdown),
        |(mut receiver, shutdown)| async move {
            let event = next_broadcast_event(&mut receiver, &shutdown).await?;
            Some((Ok(event), (receiver, shutdown)))
        },
    );
    Sse::new(stream).keep_alive(KeepAlive::new().interval(keep_alive))
}

async fn next_broadcast_event<T: Clone + Serialize>(
    receiver: &mut broadcast::Receiver<T>,
    shutdown: &ShutdownSignal,
) -> Option<Event> {
    let wait = shutdown.wait_for_shutdown();
    tokio::pin!(wait);
    loop {
        let message = tokio::select! {
            message = receiver.recv() => message,
            () = &mut wait => return None,
        };
        match message {
            Ok(message) => {
                if let Ok(event) = Event::default().json_data(&message) {
                    return Some(event);
                }
            }
            Err(RecvError::Lagged(_)) => {}
            Err(RecvError::Closed) => return None,
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use axum::body::to_bytes;
    use axum::response::IntoResponse as _;
    use tokio::time::timeout;

    const CHANGED: ChangedView = ChangedView { r#type: "changed" };

    #[derive(Clone, Serialize)]
    struct ChangedView {
        r#type: &'static str,
    }

    async fn read_body(
        receiver: broadcast::Receiver<ChangedView>,
        shutdown: ShutdownSignal,
    ) -> String {
        let response = sse_from_broadcast_receiver(receiver, shutdown, Duration::from_secs(60))
            .into_response();
        assert_eq!(response.headers()["content-type"], "text/event-stream");
        let body = timeout(
            Duration::from_secs(1),
            to_bytes(response.into_body(), usize::MAX),
        )
        .await
        .unwrap()
        .unwrap();
        String::from_utf8(body.to_vec()).unwrap()
    }

    #[tokio::test]
    async fn sends_each_message_as_json_and_ends_when_the_sender_closes() {
        let (sender, receiver) = broadcast::channel(4);
        assert!(sender.send(CHANGED).is_ok());
        assert!(sender.send(CHANGED).is_ok());
        drop(sender);
        let body = read_body(receiver, ShutdownSignal::new()).await;
        assert_eq!(body, "data: {\"type\":\"changed\"}\n\n".repeat(2));
    }

    #[tokio::test]
    async fn skips_lost_messages_after_a_lag() {
        let (sender, receiver) = broadcast::channel(1);
        assert!(sender.send(CHANGED).is_ok());
        assert!(sender.send(CHANGED).is_ok());
        drop(sender);
        let body = read_body(receiver, ShutdownSignal::new()).await;
        assert_eq!(body, "data: {\"type\":\"changed\"}\n\n");
    }

    #[tokio::test]
    async fn ends_at_shutdown() {
        let (sender, receiver) = broadcast::channel::<ChangedView>(4);
        let shutdown = ShutdownSignal::new();
        shutdown.request_shutdown();
        let body = read_body(receiver, shutdown).await;
        assert!(body.is_empty());
        drop(sender);
    }
}
