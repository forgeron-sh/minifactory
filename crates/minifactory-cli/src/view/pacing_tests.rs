//! MIS-0105 milestone 3: frames on the clock, with a fake clock and scripted keys, so no
//! test sleeps.

use std::cell::Cell;
use std::collections::VecDeque;
use std::io;
use std::rc::Rc;
use std::time::Duration;

use crossterm::event::{KeyCode, KeyEvent};
use minifactory_model::Timestamp;
use ratatui::Terminal;
use ratatui::backend::TestBackend;

use super::act::Act;
use super::look::Look;
use super::model::{Snapshot, read};
use super::screen_tests::{ctrl_c, key, screen_of};
use super::settings::{Settings, Values};
use super::tests::{Fixture, seeded};
use super::{Clock, Input, Next, REFRESH, World, event_loop_on};
use crate::failure::Failure;

#[derive(Clone, Default)]
struct Fake(Rc<Cell<Duration>>);

impl Clock for Fake {
    fn now(&self) -> Duration {
        self.0.get()
    }
}

/// A world that reads the fixture at its own moment and counts its readings.
struct Counting<'a> {
    f: &'a Fixture,
    look: Look,
    reads: u32,
}

impl World for Counting<'_> {
    fn read(&mut self, _now: Timestamp) -> Result<Snapshot, Failure> {
        self.reads += 1;
        read(&self.f.store, self.f.now)
    }

    fn carry(&mut self, _act: &Act) -> anyhow::Result<crate::output::Output> {
        Err(anyhow::anyhow!("this world does not act"))
    }

    fn raised(&self) -> crate::session::Raised {
        crate::session::Raised::NONE
    }

    fn settings(&mut self, _snapshot: &Snapshot) -> Settings {
        let mut settings = Settings::in_memory();
        settings
            .save(Values {
                look: self.look,
                ..Values::default()
            })
            .expect("kept in memory");
        settings
    }
}

/// What the loop is told, and when: the keys first, then nothing until `run` has passed on
/// the clock. Every call is one frame drawn, since the loop draws before it asks.
struct Paced {
    clock: Fake,
    keys: VecDeque<KeyEvent>,
    run: Duration,
    start: Option<Duration>,
    /// The clock at each call after the keys.
    calls: Vec<Duration>,
    /// Calls made while the keys were given.
    keyed: usize,
}

impl Paced {
    fn new(clock: &Fake, keys: &[char], run: Duration) -> Self {
        Self {
            clock: clock.clone(),
            keys: keys
                .iter()
                .map(|c| match c {
                    '\n' => key(KeyCode::Enter),
                    other => key(KeyCode::Char(*other)),
                })
                .collect(),
            run,
            start: None,
            calls: Vec::new(),
            keyed: 0,
        }
    }

    /// The calls inside the first `window` after the keys.
    fn within(&self, window: Duration) -> usize {
        let start = self.start.unwrap_or_default();
        self.calls.iter().filter(|at| **at - start < window).count()
    }
}

impl Input for Paced {
    /// A wait that ends after a frame is `Other`, as the terminal's input says it.
    fn paced(&mut self, frame: Option<Duration>, wait: Duration) -> io::Result<Next> {
        match frame {
            Some(frame) if frame < wait => Ok(match self.next(frame)? {
                Next::Timeout => Next::Other,
                other => other,
            }),
            _ => self.next(wait),
        }
    }

    fn next(&mut self, wait: Duration) -> io::Result<Next> {
        if let Some(event) = self.keys.pop_front() {
            self.keyed += 1;
            return Ok(Next::Key(event));
        }
        let now = self.clock.0.get();
        let start = *self.start.get_or_insert(now);
        self.calls.push(now);
        if now - start >= self.run {
            return Ok(Next::Key(ctrl_c()));
        }
        self.clock.0.set(now + wait);
        Ok(Next::Timeout)
    }
}

fn play(look: Look, keys: &[char], run: Duration) -> (Paced, u32) {
    let f = seeded();
    let clock = Fake::default();
    let mut input = Paced::new(&clock, keys, run);
    let mut world = Counting {
        f: &f,
        look,
        reads: 0,
    };
    let mut terminal = Terminal::new(TestBackend::new(140, 40)).expect("terminal");
    event_loop_on(&mut terminal, &mut input, &mut world, false, &clock).expect("ends");
    (input, world.reads)
}

fn moving() -> Look {
    Look {
        motion: true,
        ..Look::still()
    }
}

const SECOND: Duration = Duration::from_secs(1);

#[test]
fn home_draws_between_25_and_30_frames_in_a_second_and_missions_between_10_and_12() {
    let (home, _) = play(moving(), &[], SECOND);
    let frames = home.within(SECOND);
    assert!((25..=30).contains(&frames), "Home drew {frames}");
    let (missions, _) = play(moving(), &['7'], SECOND);
    let frames = missions.within(SECOND);
    assert!((10..=12).contains(&frames), "Missions drew {frames}");
    // Every page but Home is at the slow rate.
    for page in super::pages::Page::ALL {
        if page == super::pages::Page::Home {
            continue;
        }
        let keys: Vec<char> = super::tests::keys_to(page).chars().collect();
        let (other, _) = play(moving(), &keys, SECOND);
        assert!((10..=12).contains(&other.within(SECOND)), "{page:?}");
    }
}

#[test]
fn home_with_a_ticket_open_draws_at_the_slow_rate() {
    // Enter on the first row of what waits opens its ticket.
    let (ticket, _) = play(moving(), &['\n'], SECOND);
    let frames = ticket.within(SECOND);
    assert!(
        (10..=12).contains(&frames),
        "a ticket over Home drew {frames}"
    );
}

#[test]
fn without_motion_the_screen_is_drawn_only_after_a_key_and_a_read() {
    // Two keys, then six seconds with none: one frame at the start, one after each key,
    // and one after each of the reads at 2, 4 and 6 seconds.
    let (home, reads) = play(Look::still(), &['j', 'k'], Duration::from_secs(6));
    assert_eq!(home.keyed, 2);
    assert_eq!(home.calls.len(), 4, "{:?}", home.calls);
    assert_eq!(reads, 4, "the first reading and three more");
    let (missions, _) = play(Look::still(), &['7', 'j'], Duration::from_secs(6));
    assert_eq!(missions.calls.len(), 4, "{:?}", missions.calls);
}

#[test]
fn the_store_is_read_every_two_seconds_whatever_the_frame_rate() {
    for (keys, name) in [(&[][..], "Home"), (&['7'][..], "Missions")] {
        let (input, reads) = play(moving(), keys, Duration::from_secs(6));
        // The first reading, then one at 2, 4 and 6 seconds.
        assert_eq!(reads, 1 + 3, "{name}");
        assert!(input.calls.len() > 60, "{name} was drawn on the clock");
        let (_, slow) = play(Look::still(), keys, Duration::from_secs(6));
        assert_eq!(slow, 1 + 3, "{name} without motion");
        assert_eq!(REFRESH, Duration::from_secs(2));
    }
}

#[test]
fn a_key_reads_again_on_r_and_a_frame_never_reads() {
    let (input, reads) = play(moving(), &['r'], Duration::from_millis(1900));
    assert_eq!(reads, 2, "the first reading and `r`; frames read nothing");
    assert!(input.within(Duration::from_millis(1900)) > 50);
}

/// The screen after a frame drawn `later` after the first.
fn frame_after(look: Look, later: Duration) -> String {
    struct Jump {
        clock: Fake,
        later: Duration,
        calls: u32,
    }
    impl Input for Jump {
        fn next(&mut self, _wait: Duration) -> io::Result<Next> {
            self.calls += 1;
            Ok(match self.calls {
                1 => {
                    self.clock.0.set(self.clock.0.get() + self.later);
                    Next::Other
                }
                _ => Next::Key(ctrl_c()),
            })
        }
    }
    let f = seeded();
    let clock = Fake::default();
    let mut input = Jump {
        clock: clock.clone(),
        later,
        calls: 0,
    };
    let mut world = Counting {
        f: &f,
        look,
        reads: 0,
    };
    let mut terminal = Terminal::new(TestBackend::new(200, 50)).expect("terminal");
    event_loop_on(&mut terminal, &mut input, &mut world, false, &clock).expect("ends");
    screen_of(&terminal)
}

#[test]
fn with_motion_off_two_frames_a_second_apart_are_identical_and_with_motion_on_they_differ() {
    // The name of the project is the fixture's, so the same in both runs.
    let f_name = |screen: &str| screen.lines().count();
    let still_a = frame_after(Look::still(), Duration::ZERO);
    let still_b = frame_after(Look::still(), SECOND);
    assert!(f_name(&still_a) > 10);
    // Each run has its own fixture, hence its own project name in the sidebar: compare
    // what is right of the sidebar.
    let content = |screen: &str| {
        screen
            .lines()
            .map(|line| line.chars().skip(34).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    };
    assert_eq!(content(&still_a), content(&still_b));
    let moving_a = frame_after(moving(), Duration::ZERO);
    let moving_b = frame_after(moving(), SECOND);
    assert_ne!(content(&moving_a), content(&moving_b));
}
