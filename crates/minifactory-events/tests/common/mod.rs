//! What the tests share: a warehouse in a temporary directory and events to put in it.

use minifactory_events::{Envelope, Event, Ulid, Warehouse};
use minifactory_model::event::time::parse_rfc3339;
use serde_json::{Value, json};
use tempfile::TempDir;

pub fn warehouse() -> (TempDir, Warehouse) {
    let dir = tempfile::tempdir().expect("a temporary directory");
    let warehouse = Warehouse::new(dir.path().join("events"));
    (dir, warehouse)
}

pub fn ms(time: &str) -> i64 {
    parse_rfc3339(time).expect("an RFC 3339 time")
}

/// An event of another producer, numbered `n`, at `time`.
pub fn event(n: u64, time: &str, data: Value) -> Event {
    let at = u64::try_from(ms(time)).expect("after 1970");
    let mut event: Event = Envelope::new(
        Ulid::from_parts(at, u128::from(n)),
        "test://writer",
        "test.event.v1",
        time,
    );
    event.data = Some(data);
    event
}

pub fn simple(n: u64, time: &str) -> Event {
    event(n, time, json!({"n": n}))
}
