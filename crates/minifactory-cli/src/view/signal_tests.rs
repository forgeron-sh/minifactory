//! MIS-0040 milestone 2: TERM, HUP and INT (NB-0139, DEC-0026): the terminal is given
//! back, no new act starts, an act already writing finishes, and the code is `run`'s.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use crossterm::event::KeyCode;
use ratatui::Terminal;
use ratatui::backend::TestBackend;

use super::act_tests::{Seen, act_keys, acting, cat, goto, k, with_y};
use super::model::Section;
use super::screen_tests::{Script, key, refs, restored};
use super::{Exit, Keys, Next, POLL_SLICE, event_loop, scoped, slices};
use crate::actor::Actor;
use crate::session::Raised;

fn world(f: &super::tests::Fixture, raised: Raised, after_carry: Raised) -> Seen<'_> {
    Seen {
        f,
        actor: Actor::Human,
        raised,
        after_carry,
    }
}

fn run_keys(world: &mut Seen<'_>, keys: Vec<crossterm::event::KeyEvent>) -> Exit {
    let mut terminal = Terminal::new(TestBackend::new(200, 40)).expect("terminal");
    let mut input = Script(VecDeque::from(
        keys.into_iter().map(Next::Key).collect::<Vec<_>>(),
    ));
    event_loop(&mut terminal, &mut input, world, false).expect("ends")
}

#[test]
fn each_signal_ends_the_loop_with_the_code_a_shell_gives_it() {
    let f = acting();
    for (raised, code) in [(Raised::INT, 130), (Raised::TERM, 143), (Raised::HUP, 129)] {
        let mut world = world(&f, raised, Raised::NONE);
        assert_eq!(run_keys(&mut world, Vec::new()), Exit::Signal(code));
    }
    // Without a signal, a quit is a quit.
    let mut world = world(&f, Raised::NONE, Raised::NONE);
    assert_eq!(run_keys(&mut world, vec![k('q')]), Exit::Quit);
}

#[test]
fn no_act_starts_once_a_signal_is_caught() {
    let f = acting();
    let before = refs(&f);
    for (name, keys) in act_keys(&f) {
        let mut world = world(&f, Raised::TERM, Raised::NONE);
        let exit = run_keys(&mut world, with_y(keys));
        assert_eq!(exit, Exit::Signal(143), "{name}");
        assert_eq!(refs(&f), before, "{name} wrote after the signal");
    }
}

#[test]
fn an_act_already_writing_finishes_and_then_the_loop_ends() {
    let f = acting();
    let keys = with_y(cat(vec![
        goto(&f, Section::Waiting, "DEC-0001"),
        vec![k('v')],
    ]));
    // TERM comes while the act writes; the keys after it are never read.
    let mut after = keys;
    after.extend([k('x'), k('y')]);
    let mut world = world(&f, Raised::NONE, Raised::TERM);
    let exit = run_keys(&mut world, after);
    assert_eq!(exit, Exit::Signal(143));
    let decision = f
        .store
        .read::<minifactory_model::Decision>(minifactory_model::DecisionId::new(1))
        .expect("reads")
        .expect("exists")
        .snapshot;
    assert_eq!(
        decision.status,
        minifactory_model::DecisionStatus::Accepted,
        "the act finished, and the second one never started"
    );
}

#[test]
fn the_terminal_is_given_back_when_a_signal_ends_the_loop() {
    let f = acting();
    let mut out = Vec::new();
    let mut world = world(&f, Raised::NONE, Raised::NONE);
    world.raised = Raised::TERM;
    let exit = scoped(&mut out, false, |out| {
        let mut terminal = Terminal::new(ratatui::backend::CrosstermBackend::new(out))
            .map_err(|err| anyhow::anyhow!("{err}"))?;
        let mut input = Script(VecDeque::new());
        event_loop(&mut terminal, &mut input, &mut world, false)
    })
    .expect("ends");
    assert_eq!(exit, Exit::Signal(143));
    assert!(restored(&out), "the screen and the cursor are given back");
}

#[test]
fn the_wait_is_cut_so_a_signal_is_seen_within_250_ms() {
    assert!(POLL_SLICE <= Duration::from_millis(250));
    let pieces = slices(Duration::from_secs(2));
    assert!(
        pieces.iter().all(|piece| *piece <= POLL_SLICE),
        "{pieces:?}"
    );
    assert_eq!(pieces.iter().sum::<Duration>(), Duration::from_secs(2));
    assert_eq!(
        slices(Duration::ZERO).iter().sum::<Duration>(),
        Duration::ZERO
    );
    // A wait that finds a signal raised ends at once, with a screen to draw again.
    let mut keys = Keys::new(&|| true);
    let started = Instant::now();
    let next = super::Input::next(&mut keys, Duration::from_secs(10)).expect("waits");
    assert!(matches!(next, Next::Other));
    assert!(started.elapsed() < Duration::from_secs(1));
    let _ = key(KeyCode::Esc);
}

#[test]
fn a_hangup_ends_the_loop_with_its_own_exit_and_reads_no_more_keys() {
    let f = acting();
    let mut terminal = Terminal::new(TestBackend::new(200, 40)).expect("terminal");
    // The `q` after the hang-up must never be read: it would end the loop as a quit.
    let mut input = Script(VecDeque::from([Next::Hangup, Next::Key(k('q'))]));
    let mut world = world(&f, Raised::NONE, Raised::NONE);
    let exit = event_loop(&mut terminal, &mut input, &mut world, false).expect("ends");
    assert_eq!(exit, Exit::Hangup);
    assert_ne!(exit, Exit::Signal(129), "a real SIGHUP keeps its own path");
}

#[test]
fn the_poll_flags_that_mean_a_dead_terminal() {
    use rustix::event::PollFlags;
    for gone in [PollFlags::HUP, PollFlags::ERR, PollFlags::NVAL] {
        assert!(super::is_gone(gone), "{gone:?}");
        assert!(super::is_gone(gone | PollFlags::IN), "{gone:?} with input");
    }
    assert!(!super::is_gone(PollFlags::IN));
    assert!(!super::is_gone(PollFlags::empty()));
}
