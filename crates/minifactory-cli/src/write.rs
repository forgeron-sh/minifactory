//! What every write command shares: the store-wide lock held for the whole command, and
//! the retries when another writer moved a ref the command read.

use std::time::{SystemTime, UNIX_EPOCH};

use minifactory_model::{Refusal, Timestamp};
use minifactory_store::{StoreError};
use crate::state::{Store, Writer};

use crate::failure::Failure;

/// How many times a command reads and decides again after a conflict before it fails.
pub const ATTEMPTS: u32 = 3;

/// Why one attempt of a write stopped.
#[derive(Debug)]
pub enum Fault {
    /// From the store or the model; a conflict is tried again.
    Store(StoreError),
    /// A failure the command built, never tried again.
    Stop(Failure),
}

impl From<StoreError> for Fault {
    fn from(err: StoreError) -> Self {
        Fault::Store(err)
    }
}

impl From<Refusal> for Fault {
    fn from(refusal: Refusal) -> Self {
        Fault::Store(StoreError::Refused(refusal))
    }
}

impl From<Failure> for Fault {
    fn from(failure: Failure) -> Self {
        Fault::Stop(failure)
    }
}

/// Takes the store-wide lock for the whole command, so a concurrent `sync` never pushes
/// part of what it writes.
pub fn writer(store: &Store) -> Result<Writer<'_>, Failure> {
    store
        .writer()
        .map_err(|err| Failure::store("cannot take the store lock", &err))
}

/// Runs `attempt`, which reads what it needs, decides and writes, and runs it again when
/// another writer moved a ref it read, at most [`ATTEMPTS`] times. The last conflict is
/// reported with the head found. Any other fault ends the command: `what` failed, and
/// `fix` says where to look when the store gives no fix of its own.
pub fn retried<T>(
    what: &str,
    fix: &str,
    mut attempt: impl FnMut() -> Result<T, Fault>,
) -> Result<T, Failure> {
    let mut tries = 0;
    loop {
        tries += 1;
        match attempt() {
            Ok(value) => return Ok(value),
            Err(Fault::Stop(failure)) => return Err(failure),
            Err(Fault::Store(StoreError::Conflict {
                reference, actual, ..
            })) if tries >= ATTEMPTS => {
                let head = actual.map_or_else(|| "nothing".to_owned(), |head| head.to_string());
                return Err(Failure::new(
                    what,
                    format!(
                        "{reference} moved under each of {ATTEMPTS} attempts, so nothing was written; its head is now {head}"
                    ),
                    Some(format!("{fix}, then run the command again")),
                ));
            }
            Err(Fault::Store(StoreError::Conflict { .. })) => {}
            Err(Fault::Store(err)) => return Err(Failure::store_or(what, &err, fix.to_owned())),
        }
    }
}

/// Now, for the events that carry a time.
pub fn now() -> Timestamp {
    Timestamp::from_unix_seconds(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_secs()),
    )
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    fn conflict() -> Fault {
        Fault::Store(StoreError::Conflict {
            reference: "refs/minifactory/missions/MIS-0001".to_owned(),
            expected: None,
            actual: None,
        })
    }

    #[test]
    fn a_conflict_is_tried_again_until_an_attempt_succeeds() {
        let calls = Cell::new(0);
        let result = retried("cannot write", "minifactory show MIS-0001", || {
            calls.set(calls.get() + 1);
            if calls.get() < 3 {
                Err(conflict())
            } else {
                Ok(calls.get())
            }
        });
        assert_eq!(result, Ok(3));
        assert_eq!(calls.get(), 3);
    }

    #[test]
    fn a_conflict_on_each_of_three_attempts_fails_with_the_reference_and_its_head() {
        let calls = Cell::new(0);
        let failure = retried::<()>("cannot write", "minifactory show MIS-0001", || {
            calls.set(calls.get() + 1);
            Err(conflict())
        })
        .unwrap_err();
        assert_eq!(calls.get(), 3);
        let line = failure.to_string();
        assert!(
            line.contains("refs/minifactory/missions/MIS-0001"),
            "{line}"
        );
        assert!(line.contains("3 attempts"), "{line}");
        assert!(line.contains("head is now"), "{line}");
        assert!(line.contains("minifactory show MIS-0001"), "{line}");
        assert_eq!(line.lines().count(), 1);
    }

    #[test]
    fn any_other_fault_is_not_tried_again() {
        let calls = Cell::new(0);
        let failure = retried::<()>("cannot write", "minifactory show MIS-0001", || {
            calls.set(calls.get() + 1);
            Err(Refusal::NoRoundOpen.into())
        })
        .unwrap_err();
        assert_eq!(calls.get(), 1);
        let line = failure.to_string();
        assert!(line.contains("no round is open"), "{line}");
        assert!(line.contains("fix: minifactory show MIS-0001"), "{line}");
    }
}
