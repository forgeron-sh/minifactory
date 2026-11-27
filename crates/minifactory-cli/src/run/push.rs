//! Pushes to the authority on a thread of their own, so `run`'s poll loop never waits for
//! one (NB-0083): with an authority that takes seconds to answer, a push on the loop held
//! back the timeout and the signals `run` passes on.

use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// What the caller and the thread share, under one mutex.
#[derive(Default)]
struct State {
    /// A push was asked for since the last one started. A flag rather than a count:
    /// each push sends its refs as they are when it starts, so one push after a burst of
    /// requests sends all of it.
    requested: bool,
    /// A drive save is owed to the authority, so the next push is the full one
    /// (DEC-0020): a save writes the drive's refs, which only the full push sends. Set
    /// by a save request, and again by a full push that failed; any other push sends the
    /// session's ref alone.
    saved: bool,
    running: bool,
    /// The thread stops once nothing is requested.
    stopping: bool,
    /// Each failed push, until the caller asks.
    failures: Vec<String>,
}

#[derive(Default)]
struct Shared {
    state: Mutex<State>,
    changed: Condvar,
}

impl Shared {
    /// The state, even after a panic on the other side: it holds flags and messages
    /// that a panic cannot leave half written.
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn wait<'a>(&self, state: MutexGuard<'a, State>) -> MutexGuard<'a, State> {
        self.changed
            .wait(state)
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// Waits for a change at most until `deadline`; `None` when it has passed.
    fn wait_until<'a>(
        &self,
        state: MutexGuard<'a, State>,
        deadline: Instant,
    ) -> Option<MutexGuard<'a, State>> {
        let left = deadline.checked_duration_since(Instant::now())?;
        if left.is_zero() {
            return None;
        }
        Some(
            self.changed
                .wait_timeout(state, left)
                .unwrap_or_else(PoisonError::into_inner)
                .0,
        )
    }
}

/// The thread that pushes, one push at a time.
pub struct Pusher {
    shared: Arc<Shared>,
    /// Joined once every push completed; left to end on its own when `finish` gives up.
    thread: Option<JoinHandle<()>>,
}

impl Pusher {
    /// Starts the thread. `push` sends to the authority, or says why it could not; it is
    /// told whether a save asked for this push.
    pub fn spawn(
        mut push: impl FnMut(bool) -> Result<(), String> + Send + 'static,
    ) -> std::io::Result<Self> {
        let shared = Arc::new(Shared::default());
        let theirs = Arc::clone(&shared);
        let thread = std::thread::Builder::new()
            .name("minifactory push".to_owned())
            .spawn(move || {
                loop {
                    let mut state = theirs.lock();
                    while !state.requested && !state.stopping {
                        state = theirs.wait(state);
                    }
                    if !state.requested {
                        return;
                    }
                    state.requested = false;
                    let saved = std::mem::take(&mut state.saved);
                    state.running = true;
                    drop(state);
                    let mut pushed = vec![push(saved)];
                    if saved && pushed.iter().any(Result::is_err) {
                        // The drive's refs are still owed (DEC-0020): the next push is
                        // full again. The session's ref goes now on its own, so a full
                        // push that keeps failing (another ref diverged, a ref that
                        // cannot be read) never stops it reaching the authority.
                        theirs.lock().saved = true;
                        pushed.push(push(false));
                    }
                    let mut state = theirs.lock();
                    state.running = false;
                    state
                        .failures
                        .extend(pushed.into_iter().filter_map(Result::err));
                    theirs.changed.notify_all();
                }
            })?;
        Ok(Self {
            shared,
            thread: Some(thread),
        })
    }

    /// Asks for a push after the one in progress, if any. Never waits.
    pub fn request(&self) {
        self.shared.lock().requested = true;
        self.shared.changed.notify_all();
    }

    /// [`Self::request`], for a push that must send what a drive save wrote.
    pub fn request_save(&self) {
        {
            let mut state = self.shared.lock();
            state.requested = true;
            state.saved = true;
        }
        self.shared.changed.notify_all();
    }

    /// Whether a push runs or is asked for: until it is not, only this pusher's own
    /// requests can start one.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "run no longer waits on it since a push holds the store lock only to read; the tests check it"
        )
    )]
    pub fn busy(&self) -> bool {
        let state = self.shared.lock();
        state.requested || state.running
    }

    /// The failures since the caller last asked, each reported once.
    pub fn failures(&self) -> Vec<String> {
        std::mem::take(&mut self.shared.lock().failures)
    }

    /// Waits until no push runs or is asked for, at most until `deadline`; whether every
    /// push asked for completed.
    pub fn wait(&self, deadline: Instant) -> bool {
        let mut state = self.shared.lock();
        while state.requested || state.running {
            match self.shared.wait_until(state, deadline) {
                Some(next) => state = next,
                None => return false,
            }
        }
        true
    }

    /// Asks for a last push and waits for it, and for the one in progress, at most
    /// `limit`; whether every push asked for completed. The thread stops after them.
    pub fn finish(&mut self, limit: Duration) -> bool {
        {
            let mut state = self.shared.lock();
            state.requested = true;
            state.stopping = true;
        }
        self.shared.changed.notify_all();
        let complete = match Instant::now().checked_add(limit) {
            Some(deadline) => self.wait(deadline),
            None => self.wait_forever(),
        };
        if complete && let Some(thread) = self.thread.take() {
            // It returns as soon as it sees nothing requested, so this does not wait.
            return thread.join().is_ok();
        }
        complete
    }

    fn wait_forever(&self) -> bool {
        let mut state = self.shared.lock();
        while state.requested || state.running {
            state = self.shared.wait(state);
        }
        true
    }
}

impl Drop for Pusher {
    /// The thread stops after what is asked, instead of waiting for a request forever.
    fn drop(&mut self) {
        self.shared.lock().stopping = true;
        self.shared.changed.notify_all();
    }
}

#[cfg(test)]
mod tests;
