//! An event writer that keeps its rate by folding (#1274).
//!
//! Core §2.7 has an owner refuse an occurrence beyond its member's rate,
//! and tell its writer. An owner whose condition flaps then loses the
//! occurrence that matters most, the last: it is refused, and nothing says
//! later what the condition came to. [`PacedWriter`] publishes what the
//! rate allows as it comes. Past it, it holds the latest occurrence alone,
//! and publishes that one when the rate allows, told how many it stands
//! for.
//!
//! | An occurrence | What it does |
//! |---|---|
//! | the rate allows it, none is held | published now, [`Paced::Put`] |
//! | the rate does not | held, [`Paced::Held`]; it replaces the one held, folded into it |
//! | the held one, once the rate allows | published, its record built from the number folded into it |
//!
//! - **Its time** is when it was offered, not when it is published (core
//!   §2.6, "An occurrence seen earlier"); its key takes the seq of its
//!   publication, as every occurrence's does.
//! - **Never silent.** Each folded occurrence is counted in the one that
//!   replaced it. A held one that is refused when its time comes (its
//!   member's bound, a standby's gate) is counted ([`PacedWriter::failed`])
//!   and logged. One still held when its service closes is never
//!   published, since the rate allowed it at no time before, and the
//!   writer says so in the log as it drops.
//! - **One member.** The rate bounds each member (§2.7), and so does an
//!   event writer write one. Another writer of the member shares its
//!   budget: the held occurrence waits for what that one published too.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Weak};
use std::time::{Duration, SystemTime};

use zenkey_model::collection::Time;
use zenoh::bytes::ZBytes;

use crate::error::Result;
use crate::writer::EventWriter;

/// What a [`PacedWriter`] did with an occurrence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Paced {
    /// Published now, on this key.
    Put(String),
    /// Held: its member's rate allows the next occurrence after `after`,
    /// and this one is published then, unless a later one replaces it.
    /// `folded` were held before it since the last published, each now
    /// folded into it.
    Held { after: Duration, folded: u64 },
}

/// A record not built yet: from the number of occurrences folded into it.
type Record = Box<dyn FnOnce(u64) -> Result<ZBytes> + Send>;

/// The occurrence that waits for the rate.
struct Waiting {
    record: Record,
    time: Time,
    folded: u64,
}

struct Inner {
    writer: EventWriter,
    /// One occurrence at a time, so none overtakes the one held.
    waiting: tokio::sync::Mutex<Option<Waiting>>,
    failed: AtomicU64,
}

impl Drop for Inner {
    fn drop(&mut self) {
        if let Some(w) = self.waiting.get_mut() {
            tracing::warn!(
                member = %self.writer.member(),
                folded = w.folded,
                "an occurrence held for its member's rate is never published: its writer was \
                 dropped first"
            );
        }
    }
}

/// An event's writer that folds what its rate does not allow into the next
/// occurrence it does ([`EventWriter::paced`]): see the module.
pub struct PacedWriter {
    inner: Arc<Inner>,
}

impl PacedWriter {
    pub(crate) fn new(writer: EventWriter) -> Self {
        Self {
            inner: Arc::new(Inner {
                writer,
                waiting: tokio::sync::Mutex::new(None),
                failed: AtomicU64::new(0),
            }),
        }
    }

    /// Offers one occurrence that happens now. `record` builds its record
    /// when it is published, from the number of occurrences folded into
    /// it: 0 for one published now. An error is that of
    /// [`EventWriter::put`], nothing published and nothing held.
    ///
    /// Called on a tokio runtime, whose timer publishes what is held. Once
    /// the service is closed nothing is held: an occurrence the rate does
    /// not allow is refused, as [`EventWriter::put`] refuses it.
    pub async fn put<P: Into<ZBytes>>(
        &self,
        record: impl FnOnce(u64) -> P + Send + 'static,
    ) -> Result<Paced> {
        let time = self.inner.writer.now();
        self.offer(Box::new(move |n| Ok(record(n).into())), time)
            .await
    }

    /// [`PacedWriter::put`] of one that happened at `at` (core §2.6).
    pub async fn put_at<P: Into<ZBytes>>(
        &self,
        record: impl FnOnce(u64) -> P + Send + 'static,
        at: SystemTime,
    ) -> Result<Paced> {
        let time = self.inner.writer.time_at(at);
        self.offer(Box::new(move |n| Ok(record(n).into())), time)
            .await
    }

    pub(crate) async fn offer(&self, record: Record, time: Time) -> Result<Paced> {
        let w = &self.inner.writer;
        let mut waiting = self.inner.waiting.lock().await;
        // No task publishes what would be held now. One held before the
        // close stays so, and its loss is logged when the writer drops.
        if w.closed().is_some_and(|closed| *closed.borrow()) {
            return w
                .put_under(record(0)?, None, time, None)
                .await
                .map(Paced::Put);
        }
        let after = w.next_allowed();
        let folded = match waiting.take() {
            Some(before) => before.folded + 1,
            None if after.is_zero() => {
                return w
                    .put_under(record(0)?, None, time, None)
                    .await
                    .map(Paced::Put);
            }
            None => {
                tokio::spawn(publish_held(Arc::downgrade(&self.inner), w.closed()));
                0
            }
        };
        *waiting = Some(Waiting {
            record,
            time,
            folded,
        });
        Ok(Paced::Held { after, folded })
    }

    /// The held occurrences refused when their time came, each logged.
    #[must_use]
    pub fn failed(&self) -> u64 {
        self.inner.failed.load(Ordering::Relaxed)
    }

    /// The writer it paces.
    #[must_use]
    pub fn writer(&self) -> &EventWriter {
        &self.inner.writer
    }
}

/// Publishes the occurrence held once the rate allows it, and ends; also
/// once the writer is dropped, or its service closed.
async fn publish_held(inner: Weak<Inner>, closed: Option<tokio::sync::watch::Receiver<bool>>) {
    let close = async {
        match closed {
            Some(mut c) => {
                let _ = c.wait_for(|c| *c).await;
            }
            None => std::future::pending().await,
        }
    };
    tokio::pin!(close);
    loop {
        let Some(after) = inner.upgrade().map(|i| i.writer.next_allowed()) else {
            return;
        };
        tokio::select! {
            biased;
            () = &mut close => return,
            () = tokio::time::sleep(after) => {}
        }
        let Some(i) = inner.upgrade() else { return };
        let mut waiting = i.waiting.lock().await;
        // Another writer of the member took the occurrence allowed.
        if !i.writer.next_allowed().is_zero() {
            continue;
        }
        let Some(w) = waiting.take() else { return };
        let put = match (w.record)(w.folded) {
            Ok(record) => i.writer.put_under(record, None, w.time, None).await,
            Err(e) => Err(e),
        };
        if let Err(e) = put {
            i.failed.fetch_add(1, Ordering::Relaxed);
            tracing::warn!(
                member = %i.writer.member(),
                folded = w.folded,
                "an occurrence held for its member's rate was refused when the rate allowed it: {e}"
            );
        }
        return;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::budget::Budget;
    use std::sync::Mutex;
    use std::time::Instant;
    use zenkey_model::template::Bindings;

    /// Twice the period is the longest a held occurrence can take.
    const PERIOD: Duration = Duration::from_secs(2);

    const CONTRACT: &str = "[interface]\nname = \"flap\"\nmajor = 1\n\
        [resources.moved]\nkind = \"event\"\ntype = { raw = \"text/plain\" }\n\
        rate = \"burst(2/h)\"\nretention = \"1h\"\n";

    /// Each occurrence heard: its record, its time and when it came.
    type Heard = Arc<Mutex<Vec<(String, Option<Time>, Instant)>>>;

    /// A session of its own that hears itself, a writer of `moved` with
    /// its rate counted over [`PERIOD`], and the signal of its close.
    async fn flapping() -> (
        zenoh::Session,
        EventWriter,
        tokio::sync::watch::Sender<bool>,
        Heard,
    ) {
        let mut c = zenoh::Config::default();
        c.insert_json5("scouting/multicast/enabled", "false")
            .unwrap();
        c.insert_json5("listen/endpoints", "[]").unwrap();
        let session = zenoh::open(c).await.unwrap();
        let l = zenkey_model::contract::load_str(CONTRACT, std::path::Path::new("."), None);
        let contract = l.contract.unwrap_or_else(|| panic!("{}", l.report));
        let r = contract.resources[0].clone();
        let budget = Budget::new(&contract.iface, &r).unwrap().within(PERIOD);
        let iface = contract.iface.clone();
        let mut b = crate::ServiceBuilder::new(
            &session,
            crate::ServiceConfig::new("lab/flap".parse().unwrap()),
        );
        b.implement(crate::Implementation::new(contract)).unwrap();
        let close = tokio::sync::watch::Sender::new(false);
        let writer = b
            .event_writer(&iface, "events/moved", &Bindings::new())
            .unwrap()
            .bounded(Some(Arc::new(budget)))
            .closing(close.subscribe());
        let heard: Heard = Arc::default();
        let h = Arc::clone(&heard);
        session
            .declare_subscriber("zk2/lab/flap/flap.v1/events/moved/*")
            .callback(move |s| {
                let time = crate::inband::event_time(&s);
                let s = crate::inband::read(s).into_sample();
                let text = String::from_utf8(s.payload().to_bytes().into_owned()).unwrap();
                h.lock().unwrap().push((text, time, Instant::now()));
            })
            .background()
            .await
            .unwrap();
        (session, writer, close, heard)
    }

    fn records(h: &Heard) -> Vec<String> {
        h.lock().unwrap().iter().map(|(r, ..)| r.clone()).collect()
    }

    /// #1274: what the rate allows is published as it comes; past it the
    /// latest alone, once the rate allows, told how many it stands for and
    /// timed when it was offered.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn the_latest_is_published_when_the_rate_allows_and_counts_the_rest() {
        let (_session, writer, _close, heard) = flapping().await;
        assert_eq!(
            writer.rate(),
            Some(zenkey_model::contract::Rate::Burst(2)),
            "its contract's"
        );
        let w = writer.paced();
        let put = |v: u32| w.put(move |n| format!("{v}, {n} folded"));
        let start = Instant::now();
        assert!(matches!(put(1).await.unwrap(), Paced::Put(_)));
        assert!(matches!(put(2).await.unwrap(), Paced::Put(_)));
        for (v, before) in [(3, 0), (4, 1), (5, 2)] {
            match put(v).await.unwrap() {
                Paced::Held { after, folded } => {
                    assert_eq!(folded, before);
                    assert!(after <= PERIOD && !after.is_zero(), "{after:?}");
                }
                now => panic!("beyond the rate: {now:?}"),
            }
        }
        let offered = w.writer().now();
        assert_eq!(records(&heard), ["1, 0 folded", "2, 0 folded"]);
        while heard.lock().unwrap().len() < 3 {
            assert!(start.elapsed() < Duration::from_secs(20), "never published");
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        let (record, time, at) = heard.lock().unwrap()[2].clone();
        assert_eq!(record, "5, 2 folded");
        assert!(at.duration_since(start) >= PERIOD, "within the rate");
        let ms = |t: Time| t.unix_ms(0).expect("a time");
        assert!(ms(time.expect("an event")) <= ms(offered), "when offered");
        assert_eq!(w.failed(), 0);
    }

    /// One held when its service closes, or its writer drops, is never
    /// published. After a close none is held: the writer it paces answers.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn nothing_is_published_once_closed_or_dropped() {
        for dropped in [false, true] {
            let (_session, writer, close, heard) = flapping().await;
            let w = writer.paced();
            for v in 0..3 {
                w.put(move |_| format!("{v}")).await.unwrap();
            }
            let kept = if dropped {
                drop(w);
                None
            } else {
                close.send_replace(true);
                Some(w)
            };
            tokio::time::sleep(PERIOD + Duration::from_millis(500)).await;
            assert_eq!(records(&heard), ["0", "1"], "dropped: {dropped}");
            let Some(w) = kept else { continue };
            for v in 3..5 {
                let put = w.put(move |n| format!("{v}, {n} folded")).await.unwrap();
                assert!(matches!(put, Paced::Put(_)), "the rate allows it: {put:?}");
            }
            let refused = w.put(|_| "5").await.expect_err("no one would publish it");
            let crate::Error::Budget(r) = &refused else {
                panic!("not its rate's refusal: {refused}");
            };
            assert!(r.retry_after().is_some_and(|d| d <= PERIOD), "{refused}");
        }
    }
}
