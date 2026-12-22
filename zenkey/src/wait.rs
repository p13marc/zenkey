//! Waiting for a GET's replies, with an end of this crate's own (#1280).

use std::time::Duration;
use tokio::time::Instant;

/// How much longer than its GET's timeout a wait for the replies lasts.
const GRACE: Duration = Duration::from_secs(1);

/// The replies of one GET.
///
/// zenoh ends a GET at its timeout from the session's own `net` runtime,
/// and dropping the sender there is what ends the wait. Where that thread
/// is blocked, by a process that runs its own work on it, no timer fires
/// and the wait never ended (#1280). This one ends [`GRACE`] after the
/// timeout, whatever zenoh does.
pub(crate) struct Waited<T> {
    replies: flume::Receiver<T>,
    /// `None` outside a tokio runtime, which has no timer to end it by.
    end: Option<Instant>,
    cut: bool,
}

impl<T> Waited<T> {
    /// The replies of a GET asked just now with `timeout`.
    pub(crate) fn new(replies: flume::Receiver<T>, timeout: Duration) -> Self {
        let end = tokio::runtime::Handle::try_current()
            .is_ok()
            .then(|| timeout.checked_add(GRACE))
            .flatten()
            // A timeout no instant can hold is a wait without an end, as
            // its caller asked.
            .and_then(|t| Instant::now().checked_add(t));
        Self {
            replies,
            end,
            cut: false,
        }
    }

    /// The next reply; `None` once the GET ended, or at this wait's end.
    /// What has arrived is handed over first, however late it is read.
    pub(crate) async fn next(&mut self) -> Option<T> {
        let Some(end) = self.end else {
            return self.replies.recv_async().await.ok();
        };
        match tokio::time::timeout_at(end, self.replies.recv_async()).await {
            Ok(reply) => reply.ok(),
            Err(_) => {
                if !self.cut {
                    tracing::warn!(
                        "a GET did not end {GRACE:?} after its timeout: zenoh's own timer did not \
                         run, so this process may be blocking zenoh's `net` threads"
                    );
                }
                self.cut = true;
                None
            }
        }
    }

    /// Whether the wait ended with the GET still open: what came is not
    /// known to be all of it, as when zenoh ends a GET at its timeout with an
    /// error reply. A read that says whether it was complete asks this; one
    /// that does not tell a timed-out GET from another has no use for it.
    pub(crate) fn cut(&self) -> bool {
        self.cut
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_get_nothing_ends_is_waited_for_its_timeout_and_a_grace() {
        const TIMEOUT: Duration = Duration::from_millis(200);
        let (tx, rx) = flume::unbounded();
        let asked = Instant::now();
        let mut replies = Waited::new(rx, TIMEOUT);
        tx.send(1).unwrap();
        assert_eq!(replies.next().await, Some(1));
        assert!(!replies.cut());
        assert_eq!(replies.next().await, None);
        assert!(asked.elapsed() >= TIMEOUT + GRACE, "{:?}", asked.elapsed());
        assert!(replies.cut());
        // One that came meanwhile is still handed over.
        tx.send(2).unwrap();
        assert_eq!(replies.next().await, Some(2));
    }

    #[tokio::test]
    async fn a_get_that_ends_is_whole() {
        let (tx, rx) = flume::unbounded();
        let mut replies = Waited::new(rx, Duration::MAX);
        tx.send(1).unwrap();
        drop(tx);
        assert_eq!(replies.next().await, Some(1));
        assert_eq!(replies.next().await, None);
        assert!(!replies.cut());
    }

    #[test]
    fn outside_a_runtime_the_get_alone_ends_the_wait() {
        let (tx, rx) = flume::unbounded();
        let mut replies = Waited::new(rx, Duration::from_secs(1));
        tx.send(1).unwrap();
        drop(tx);
        let mut next = std::pin::pin!(replies.next());
        let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
        assert_eq!(next.as_mut().poll(&mut cx), std::task::Poll::Ready(Some(1)));
    }
}
