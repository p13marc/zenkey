//! This host's clocks, where a suspend of the host matters (#1287, #1305).
//!
//! [`Instant`] is `CLOCK_MONOTONIC` on Linux and Android, which stops while
//! the host is suspended. `CLOCK_BOOTTIME` runs on. Two things count on
//! the difference:
//! - **an owner's windows** ([`crate::config_v1::OwnerClock`]) elapse on
//!   the boot clock ([`since_boot`]);
//! - **a subscription's ages** (`freshness.v1` §2.5) keep [`Instant`],
//!   which this crate's public types hold, and count beside it how long the
//!   host was suspended ([`Moment`]).
//!
//! **A host with no such clock** known here, anything but Linux and
//! Android, has none: [`since_boot`] is `None`, a [`Moment`] counts no
//! suspend, and every age is [`Instant`]'s, whatever that clock does over a
//! suspend there.
//!
//! Were [`Instant`] to become the boot clock on Linux, the two would never
//! part: a [`Moment`] would count no suspend, and an age would hold the
//! time suspended by its instants alone, with no loss marked.

use std::sync::OnceLock;
use std::time::{Duration, Instant};

/// The time since this host booted, the time it was suspended counted;
/// `None` where the host has no such clock.
#[cfg(any(target_os = "linux", target_os = "android"))]
pub(crate) fn since_boot() -> Option<Duration> {
    let mut t = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: `clock_gettime` writes one `timespec` through a valid pointer.
    let rc = unsafe { libc::clock_gettime(libc::CLOCK_BOOTTIME, &raw mut t) };
    if rc != 0 {
        return None;
    }
    Some(Duration::new(
        u64::try_from(t.tv_sec).ok()?,
        u32::try_from(t.tv_nsec).ok()?,
    ))
}

/// No clock of this host is known here to count a suspend.
#[cfg(not(any(target_os = "linux", target_os = "android")))]
pub(crate) fn since_boot() -> Option<Duration> {
    None
}

/// Where this process counts its monotonic time from, and whether its host
/// has a boot clock: decided once, so that no two readings disagree on it.
fn origin() -> (Instant, bool) {
    static ORIGIN: OnceLock<(Instant, bool)> = OnceLock::new();
    *ORIGIN.get_or_init(|| (Instant::now(), since_boot().is_some()))
}

/// An instant on the monotonic clock, with how far the boot clock read
/// ahead of the monotonic one just before it and just after it: what tells
/// how long the host was suspended between two of them (`freshness.v1`
/// §2.5, "A suspend").
///
/// **Two clocks cannot be read at once.** A thread stopped between two
/// readings would show as time the boot clock counted and the monotonic one
/// did not, which is what a suspend looks like. So the boot clock is read
/// on both sides of the instant, and [`Moment::slept_since`] takes the
/// reading before the later instant and the one after the earlier. What it
/// returns is then never more than the host was suspended between the two
/// instants. It is less by at most the time the two moments took to read,
/// so a suspend that falls inside one of those readings is not counted for
/// that moment.
///
/// Two moments are ordered, and told apart, by their instant alone.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Moment {
    at: Instant,
    /// The boot clock less the monotonic time since [`origin`]: at least
    /// the first at `at`, at most the second, a simulated suspend added to
    /// both. It grows by the time the host is suspended, and by nothing
    /// else. On a host with no boot clock it is the simulated suspend
    /// alone.
    ahead: (Duration, Duration),
}

impl Moment {
    /// Now. `simulated` is how long a test has had the host suspended so
    /// far ([`crate::consumer::Subscription::simulate_suspend`]): the boot
    /// clock reads that much further on, as it does after a suspend.
    pub(crate) fn now(simulated: Duration) -> Self {
        let (origin, counted) = origin();
        let before = since_boot();
        let at = Instant::now();
        let after = since_boot();
        let awake = at.saturating_duration_since(origin);
        let ahead = if counted {
            // A reading that failed bounds nothing: zero is under every
            // reading, and no reading is over the longest time.
            (
                before.map_or(Duration::ZERO, |b| b.saturating_sub(awake)),
                after.map_or(Duration::MAX, |a| a.saturating_sub(awake)),
            )
        } else {
            (Duration::ZERO, Duration::ZERO)
        };
        Self {
            at,
            ahead: (
                ahead.0.saturating_add(simulated),
                ahead.1.saturating_add(simulated),
            ),
        }
    }

    /// `at` alone, as a caller hands it over: no suspend is counted to it
    /// or from it.
    pub(crate) fn of(at: Instant) -> Self {
        Self {
            at,
            ahead: (Duration::ZERO, Duration::MAX),
        }
    }

    /// Its instant on the monotonic clock.
    pub(crate) fn instant(self) -> Instant {
        self.at
    }

    /// The moment `by` before this one, the host awake in between; this
    /// one where the monotonic clock cannot go back that far.
    pub(crate) fn earlier(self, by: Duration) -> Self {
        Self {
            at: self.at.checked_sub(by).unwrap_or(self.at),
            ..self
        }
    }

    /// How long the host was suspended between `earlier` and this moment:
    /// what the boot clock counted beyond the monotonic one. Never more
    /// than it was, and zero where it was not ([`Moment`]).
    pub(crate) fn slept_since(self, earlier: Self) -> Duration {
        self.ahead.0.saturating_sub(earlier.ahead.1)
    }
}

impl PartialEq for Moment {
    fn eq(&self, other: &Self) -> bool {
        self.at == other.at
    }
}

impl Eq for Moment {}

impl PartialOrd for Moment {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Moment {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.at.cmp(&other.at)
    }
}

/// A reader's clock for an age (`freshness.v1` §2.5): the time awake, on
/// the monotonic clock, and the time the host was suspended.
impl zenkey_model::freshness::Arrival for Moment {
    fn since(self, earlier: Self) -> Duration {
        self.at
            .saturating_duration_since(earlier.at)
            .saturating_add(self.slept_since(earlier))
    }
}

#[cfg(test)]
mod tests {
    use super::Moment;
    use std::time::Duration;
    use zenkey_model::freshness::Arrival;

    /// #1305: a thread kept busy, or stopped, between two readings is not a
    /// suspended host. No test suspends its host, so over a busy wait and
    /// over readings made back to back the time slept is zero, to the
    /// nanosecond: it is a lower bound, never an estimate that could come
    /// out above. The age is then the monotonic clock's own.
    #[test]
    fn a_busy_thread_is_not_read_as_a_suspended_host() {
        let first = Moment::now(Duration::ZERO);
        let mut last = first;
        let mut readings = 0_u32;
        while first.instant().elapsed() < Duration::from_millis(50) {
            let now = Moment::now(Duration::ZERO);
            assert_eq!(now.slept_since(last), Duration::ZERO);
            assert_eq!(now.slept_since(first), Duration::ZERO);
            assert_eq!(last.slept_since(now), Duration::ZERO, "nor backwards");
            last = now;
            readings += 1;
        }
        assert!(readings > 0);
        // Read once the 50 ms are over: the last reading of the loop was
        // made just before them.
        let end = Moment::now(Duration::ZERO);
        assert_eq!(end.slept_since(first), Duration::ZERO);
        assert!(end.since(first) >= Duration::from_millis(50));
        assert_eq!(
            end.since(first),
            end.instant().duration_since(first.instant()),
            "the age is the time awake"
        );
    }

    /// On Linux the readings are the boot clock's, which is never behind
    /// the monotonic one, and each moment's two are in order.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_moment_reads_the_boot_clock_on_both_sides_of_its_instant() {
        let (origin, counted) = super::origin();
        assert!(counted, "Linux has the clock");
        let before = super::since_boot().expect("Linux has the clock");
        let m = Moment::now(Duration::ZERO);
        let after = super::since_boot().expect("Linux has the clock");
        let awake = m.instant().duration_since(origin);
        assert!(m.ahead.0 <= m.ahead.1, "{m:?}");
        assert!(before.saturating_sub(awake) <= m.ahead.0, "{m:?}");
        assert!(m.ahead.1 <= after.saturating_sub(awake), "{m:?}");
        let mut t = libc::timespec {
            tv_sec: 0,
            tv_nsec: 0,
        };
        // SAFETY: `clock_gettime` writes one `timespec` through a valid pointer.
        let rc = unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &raw mut t) };
        assert_eq!(rc, 0);
        let monotonic = Duration::new(
            u64::try_from(t.tv_sec).unwrap(),
            u32::try_from(t.tv_nsec).unwrap(),
        );
        assert!(super::since_boot().unwrap() >= monotonic);
    }

    /// A simulated suspend shows between a moment read before it and one
    /// read after, never more than was simulated, and between no two
    /// moments on one side of it. A moment made of an instant alone counts
    /// none either way, and one moved back keeps what it counts.
    #[test]
    fn a_simulated_suspend_shows_between_the_moments_around_it() {
        let slept = Duration::from_secs(30);
        let before = Moment::now(Duration::ZERO);
        let after = Moment::now(slept);
        let later = Moment::now(slept);
        let counted = after.slept_since(before);
        assert!(counted <= slept, "never more than it slept: {counted:?}");
        assert!(
            counted > slept - Duration::from_secs(1),
            "less by the time the two readings took: {counted:?}"
        );
        assert!(after.since(before) >= slept, "the age holds it whole");
        assert_eq!(later.slept_since(after), Duration::ZERO, "both after it");
        assert_eq!(before.slept_since(after), Duration::ZERO, "nor backwards");

        let alone = Moment::of(after.instant());
        assert_eq!(alone, after, "the same instant");
        assert_eq!(alone.slept_since(before), Duration::ZERO);
        assert_eq!(
            later.slept_since(Moment::of(before.instant())),
            Duration::ZERO
        );

        let back = before.earlier(Duration::from_millis(5));
        assert_eq!(before.instant() - back.instant(), Duration::from_millis(5));
        assert_eq!(after.slept_since(back), counted, "awake in between");
        let unmoved = before.earlier(Duration::MAX);
        assert_eq!(
            unmoved.instant(),
            before.instant(),
            "no instant that far back"
        );
    }
}
