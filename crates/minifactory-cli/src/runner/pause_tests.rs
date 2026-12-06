//! MIS-0287 milestone 1: a pool whose sessions fail waits longer after each failure.

use std::time::{Duration, Instant};

use super::pause::{MAX_PAUSE, Pauses};

const BASE: Duration = Duration::from_secs(5);

#[test]
fn a_pool_that_never_failed_does_not_wait() {
    let pauses = Pauses::new(BASE);
    assert_eq!(pauses.left("local", Instant::now()), None);
}

#[test]
fn each_failure_doubles_the_wait_until_the_cap() {
    let pauses = Pauses::new(BASE);
    let start = Instant::now();
    let mut waits = Vec::new();
    for _ in 0..12 {
        pauses.failed("local", start);
        waits.push(pauses.left("local", start).expect("a wait"));
    }
    assert_eq!(waits[0], BASE);
    assert_eq!(waits[1], BASE * 2);
    assert_eq!(waits[2], BASE * 4);
    assert!(waits.windows(2).all(|pair| pair[0] <= pair[1]));
    assert_eq!(waits[11], MAX_PAUSE);
}

#[test]
fn the_wait_runs_out_with_time() {
    let pauses = Pauses::new(BASE);
    let start = Instant::now();
    pauses.failed("local", start);
    assert_eq!(
        pauses.left("local", start + Duration::from_secs(2)),
        Some(Duration::from_secs(3))
    );
    assert_eq!(pauses.left("local", start + BASE), None);
}

#[test]
fn a_good_session_ends_the_wait_and_the_count() {
    let pauses = Pauses::new(BASE);
    let start = Instant::now();
    pauses.failed("local", start);
    pauses.failed("local", start);
    pauses.succeeded("local");
    assert_eq!(pauses.left("local", start), None);
    pauses.failed("local", start);
    assert_eq!(pauses.left("local", start), Some(BASE));
}

#[test]
fn pools_wait_on_their_own() {
    let pauses = Pauses::new(BASE);
    let start = Instant::now();
    pauses.failed("a", start);
    assert_eq!(pauses.left("b", start), None);
}
