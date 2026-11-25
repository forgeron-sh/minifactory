//! Pushes to the authority on a thread of their own, so `run`'s poll loop never waits for
//! one (NB-0083).

use std::time::{Duration, Instant};

/// The thread that pushes, and what it shares with the caller.
pub struct Pusher {}

impl Pusher {
    pub fn spawn(
        _push: impl FnMut() -> Result<(), String> + Send + 'static,
    ) -> std::io::Result<Self> {
        Ok(Self {})
    }

    pub fn request(&self) {}

    pub fn busy(&self) -> bool {
        false
    }

    pub fn failures(&self) -> Vec<String> {
        Vec::new()
    }

    pub fn wait(&self, _deadline: Instant) -> bool {
        false
    }

    pub fn finish(&mut self, _limit: Duration) -> bool {
        false
    }
}

#[cfg(test)]
mod tests;
