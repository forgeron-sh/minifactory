//! How long a pool waits after a session failed. An agent that cannot start (a lost
//! sign-in, a missing program) fails at once, and claiming again every poll would fill the
//! server with sessions that all end the same way.

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

/// The longest a pool waits, however many sessions failed.
pub const MAX_PAUSE: Duration = Duration::from_secs(300);

#[derive(Debug)]
struct Failing {
    count: u32,
    until: Instant,
}

/// The failures of each pool of a machine, since its last good session.
#[derive(Debug)]
pub struct Pauses {
    base: Duration,
    pools: Mutex<BTreeMap<String, Failing>>,
}

impl Pauses {
    /// `base` is the wait after the first failure; each one after doubles it.
    pub fn new(base: Duration) -> Self {
        Self {
            base,
            pools: Mutex::new(BTreeMap::new()),
        }
    }

    // A panicking session must not freeze the others: each entry changes in one step.
    fn lock(&self) -> MutexGuard<'_, BTreeMap<String, Failing>> {
        self.pools.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// A session of `pool` failed at `now`.
    pub fn failed(&self, pool: &str, now: Instant) {
        let mut pools = self.lock();
        let count = pools.get(pool).map_or(0, |failing| failing.count);
        let count = count.saturating_add(1);
        let doublings = count.saturating_sub(1).min(16);
        let wait = self.base.saturating_mul(1_u32 << doublings).min(MAX_PAUSE);
        pools.insert(
            pool.to_owned(),
            Failing {
                count,
                until: now + wait,
            },
        );
    }

    /// A session of `pool` ended well: its failures are forgotten.
    pub fn succeeded(&self, pool: &str) {
        self.lock().remove(pool);
    }

    /// How long `pool` still waits at `now`, if it does.
    pub fn left(&self, pool: &str, now: Instant) -> Option<Duration> {
        let until = self.lock().get(pool)?.until;
        let left = until.saturating_duration_since(now);
        (!left.is_zero()).then_some(left)
    }
}
