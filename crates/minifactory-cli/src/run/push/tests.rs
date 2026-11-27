use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::Pusher;

/// A push that sleeps, counts the pushes started and completed, the most that ran at
/// once, and fails while `failing` is above zero, counting it down.
#[derive(Clone)]
struct Fake {
    sleep: Duration,
    started: Arc<AtomicUsize>,
    completed: Arc<AtomicUsize>,
    running: Arc<AtomicUsize>,
    most: Arc<AtomicUsize>,
    failing: Arc<Mutex<usize>>,
    /// For each push started, whether it was the full one.
    full: Arc<Mutex<Vec<bool>>>,
}

impl Fake {
    fn new(sleep: Duration) -> Self {
        Self {
            sleep,
            started: Arc::default(),
            completed: Arc::default(),
            running: Arc::default(),
            most: Arc::default(),
            failing: Arc::default(),
            full: Arc::default(),
        }
    }

    fn pusher(&self) -> Pusher {
        let fake = self.clone();
        Pusher::spawn(move |full| {
            fake.full.lock().unwrap().push(full);
            fake.started.fetch_add(1, Ordering::SeqCst);
            let now = fake.running.fetch_add(1, Ordering::SeqCst) + 1;
            fake.most.fetch_max(now, Ordering::SeqCst);
            std::thread::sleep(fake.sleep);
            fake.running.fetch_sub(1, Ordering::SeqCst);
            fake.completed.fetch_add(1, Ordering::SeqCst);
            let mut failing = fake.failing.lock().unwrap();
            if *failing > 0 {
                *failing -= 1;
                return Err(format!(
                    "push {} refused",
                    fake.started.load(Ordering::SeqCst)
                ));
            }
            Ok(())
        })
        .unwrap()
    }

    fn started(&self) -> usize {
        self.started.load(Ordering::SeqCst)
    }

    fn full(&self) -> Vec<bool> {
        self.full.lock().unwrap().clone()
    }

    fn completed(&self) -> usize {
        self.completed.load(Ordering::SeqCst)
    }

    /// Waits until `count` pushes have started, at most five seconds.
    fn wait_started(&self, count: usize) {
        let deadline = Instant::now() + Duration::from_secs(5);
        while self.started() < count && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(1));
        }
        assert!(self.started() >= count, "{} started", self.started());
    }
}

#[test]
fn a_request_returns_at_once_while_a_push_sleeps() {
    let fake = Fake::new(Duration::from_secs(2));
    let pusher = fake.pusher();
    let first = Instant::now();
    pusher.request();
    assert!(
        first.elapsed() < Duration::from_millis(100),
        "{:?}",
        first.elapsed()
    );
    fake.wait_started(1);
    assert_eq!(fake.completed(), 0, "the push sleeps");
    let second = Instant::now();
    pusher.request();
    assert!(
        second.elapsed() < Duration::from_millis(100),
        "{:?}",
        second.elapsed()
    );
    assert!(pusher.busy());
}

#[test]
fn five_requests_during_one_push_give_exactly_one_more() {
    let fake = Fake::new(Duration::from_millis(300));
    let pusher = fake.pusher();
    pusher.request();
    fake.wait_started(1);
    for _ in 0..5 {
        pusher.request();
    }
    assert!(pusher.wait(Instant::now() + Duration::from_secs(5)));
    assert_eq!(fake.completed(), 2);
    assert!(!pusher.busy());
    // Nothing more comes later.
    std::thread::sleep(Duration::from_millis(400));
    assert_eq!(fake.started(), 2);
    assert_eq!(
        fake.most.load(Ordering::SeqCst),
        1,
        "two pushes ran at once"
    );
}

#[test]
fn finish_waits_for_a_push_in_progress_and_the_last_one() {
    let fake = Fake::new(Duration::from_millis(300));
    let mut pusher = fake.pusher();
    pusher.request();
    fake.wait_started(1);
    let start = Instant::now();
    assert!(pusher.finish(Duration::from_secs(5)));
    // The push in progress, then the last one finish requested, one after the other.
    assert_eq!(fake.completed(), 2);
    assert!(
        start.elapsed() >= Duration::from_millis(300),
        "{:?}",
        start.elapsed()
    );
    assert_eq!(
        fake.most.load(Ordering::SeqCst),
        1,
        "two pushes ran at once"
    );
}

#[test]
fn finish_returns_at_its_limit_when_a_push_outlasts_it() {
    let fake = Fake::new(Duration::from_secs(3));
    let mut pusher = fake.pusher();
    pusher.request();
    fake.wait_started(1);
    let start = Instant::now();
    assert!(!pusher.finish(Duration::from_millis(500)));
    let waited = start.elapsed();
    assert!(waited >= Duration::from_millis(500), "{waited:?}");
    assert!(waited < Duration::from_millis(1500), "{waited:?}");
    assert_eq!(fake.completed(), 0);
}

#[test]
fn a_failed_push_is_reported_once() {
    let fake = Fake::new(Duration::from_millis(10));
    *fake.failing.lock().unwrap() = 1;
    let mut pusher = fake.pusher();
    pusher.request();
    assert!(pusher.wait(Instant::now() + Duration::from_secs(5)));
    assert_eq!(pusher.failures(), ["push 1 refused"]);
    assert_eq!(pusher.failures(), Vec::<String>::new());
    // A push that succeeds reports nothing.
    assert!(pusher.finish(Duration::from_secs(5)));
    assert_eq!(fake.completed(), 2);
    assert_eq!(pusher.failures(), Vec::<String>::new());
}

// MIS-0048 milestone 2: a push after a drive save is the full one; any other sends the
// session's ref alone.

#[test]
fn plain_requests_alone_give_the_one_ref_push() {
    let fake = Fake::new(Duration::from_millis(300));
    let pusher = fake.pusher();
    pusher.request();
    fake.wait_started(1);
    for _ in 0..3 {
        pusher.request();
    }
    assert!(pusher.wait(Instant::now() + Duration::from_secs(5)));
    assert_eq!(fake.full(), [false, false]);
}

#[test]
fn a_save_request_coalesced_with_plain_requests_gives_one_full_push() {
    let fake = Fake::new(Duration::from_millis(300));
    let pusher = fake.pusher();
    pusher.request();
    fake.wait_started(1);
    pusher.request();
    pusher.request_save();
    pusher.request();
    assert!(pusher.wait(Instant::now() + Duration::from_secs(5)));
    assert_eq!(
        fake.full(),
        [false, true],
        "one full push after the plain one"
    );
    assert_eq!(fake.completed(), 2);
}

#[test]
fn a_save_request_on_an_idle_pusher_gives_a_full_push_and_the_next_plain_one_is_not() {
    let fake = Fake::new(Duration::from_millis(10));
    let pusher = fake.pusher();
    pusher.request_save();
    assert!(pusher.wait(Instant::now() + Duration::from_secs(5)));
    pusher.request();
    assert!(pusher.wait(Instant::now() + Duration::from_secs(5)));
    assert_eq!(fake.full(), [true, false]);
}

#[test]
fn a_save_request_during_a_push_in_progress_is_not_lost() {
    let fake = Fake::new(Duration::from_millis(300));
    let pusher = fake.pusher();
    pusher.request_save();
    fake.wait_started(1);
    pusher.request_save();
    assert!(pusher.wait(Instant::now() + Duration::from_secs(5)));
    assert_eq!(fake.full(), [true, true]);
}

#[test]
fn the_last_push_of_finish_is_plain_when_no_save_asked() {
    let fake = Fake::new(Duration::from_millis(10));
    let mut pusher = fake.pusher();
    assert!(pusher.finish(Duration::from_secs(5)));
    assert_eq!(fake.full(), [false]);
}

// MIS-0049 milestone 1: a save stays owed until a full push succeeds (DEC-0020), and a
// failed full push is followed at once by a push of the session's ref alone.

#[test]
fn a_failed_full_push_makes_the_next_pushes_full_until_one_succeeds() {
    let fake = Fake::new(Duration::from_millis(10));
    *fake.failing.lock().unwrap() = 1;
    let pusher = fake.pusher();
    let deadline = || Instant::now() + Duration::from_secs(5);
    pusher.request_save();
    assert!(pusher.wait(deadline()));
    pusher.request();
    assert!(pusher.wait(deadline()));
    pusher.request();
    assert!(pusher.wait(deadline()));
    assert_eq!(fake.full(), [true, false, true, false]);
}

#[test]
fn finish_after_a_failed_full_push_is_a_full_push() {
    let fake = Fake::new(Duration::from_millis(100));
    *fake.failing.lock().unwrap() = 1;
    let mut pusher = fake.pusher();
    pusher.request_save();
    // Once the save's push started, so finish's request does not coalesce with it.
    fake.wait_started(1);
    assert!(pusher.finish(Duration::from_secs(5)));
    assert_eq!(fake.full(), [true, false, true]);
}

#[test]
fn a_failed_plain_push_leaves_the_next_one_plain() {
    let fake = Fake::new(Duration::from_millis(10));
    *fake.failing.lock().unwrap() = 1;
    let pusher = fake.pusher();
    pusher.request();
    assert!(pusher.wait(Instant::now() + Duration::from_secs(5)));
    pusher.request();
    assert!(pusher.wait(Instant::now() + Duration::from_secs(5)));
    assert_eq!(fake.full(), [false, false]);
}

#[test]
fn wait_after_a_failed_full_push_returns_once_its_one_ref_push_completed() {
    let fake = Fake::new(Duration::from_millis(100));
    *fake.failing.lock().unwrap() = 1;
    let pusher = fake.pusher();
    pusher.request_save();
    assert!(pusher.wait(Instant::now() + Duration::from_secs(5)));
    assert_eq!(fake.completed(), 2);
    assert_eq!(pusher.failures().len(), 1);
}
