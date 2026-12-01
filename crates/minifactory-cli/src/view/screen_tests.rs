//! MIS-0038 milestone 2: the drawing, the keys, the refresh and the restore, on ratatui's
//! test backend.

use std::collections::VecDeque;
use std::io;
use std::process::Command;
use std::time::Duration;

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers};
use minifactory_model::Timestamp;
use ratatui::Terminal;
use ratatui::backend::TestBackend;

use super::app::{Action, App, Flow, action};
use super::draw::draw;
use super::model::{Section, read};
use super::tests::{Fixture, seeded};
use super::{Input, Next, World, event_loop, leave, scoped};

pub(super) fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

pub(super) fn ctrl_c() -> KeyEvent {
    KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)
}

pub(super) fn screen_of(terminal: &Terminal<TestBackend>) -> String {
    let buffer = terminal.backend().buffer();
    (0..buffer.area.height)
        .map(|y| {
            (0..buffer.area.width)
                .map(|x| buffer[(x, y)].symbol())
                .collect::<String>()
                .trim_end()
                .to_owned()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn drawn(app: &App) -> String {
    // Wide enough that no row of the fixture wraps.
    let mut terminal = Terminal::new(TestBackend::new(200, 40)).expect("terminal");
    terminal.draw(|frame| draw(frame, app)).expect("draws");
    screen_of(&terminal)
}

fn app_of(f: &Fixture) -> App {
    App::new(read(&f.store, f.now).expect("reads"))
}

/// The row of the left panel in reverse video: the selected one.
pub(super) fn selected_line(app: &App) -> String {
    let mut terminal = Terminal::new(TestBackend::new(200, 40)).expect("terminal");
    terminal.draw(|frame| draw(frame, app)).expect("draws");
    let buffer = terminal.backend().buffer();
    let found: Vec<String> = (1..buffer.area.height)
        .filter(|y| {
            buffer[(3, *y)]
                .style()
                .add_modifier
                .contains(ratatui::style::Modifier::REVERSED)
        })
        .map(|y| {
            (0..80)
                .map(|x| buffer[(x, y)].symbol())
                .collect::<String>()
                .trim_end()
                .to_owned()
        })
        .collect();
    assert_eq!(found.len(), 1, "one selected row: {found:?}");
    found.into_iter().next().unwrap_or_default()
}

#[test]
fn the_whole_screen_shows_the_header_the_four_sections_and_the_footer() {
    let f = seeded();
    let screen = drawn(&app_of(&f));
    let repo = f.store.workdir().and_then(|p| p.file_name()).expect("name");
    assert!(
        screen.contains(&*repo.to_string_lossy()),
        "header names the repository:\n{screen}"
    );
    for text in [
        "RUNNING · 2",
        "NEEDS YOU · 3",
        "QUEUED · 1",
        "DONE · 1",
        "MIS-0001",
        "MIS-0002",
        "QST-0001",
        "MIS-0003",
        "MIS-0005",
        "MIS-0002",
        "MIS-0004",
        "q quit",
        "Tab",
    ] {
        assert!(screen.contains(text), "{text:?} missing:\n{screen}");
    }
    // The sections are drawn in order.
    let at = |title: &str| screen.find(title).expect(title);
    assert!(at("NEEDS YOU") < at("RUNNING"));
    assert!(at("RUNNING") < at("QUEUED"));
    assert!(at("QUEUED") < at("DONE"));
    // The first row of the first section is selected.
    assert!(selected_line(&app_of(&f)).contains("QST-0001"), "{screen}");
}

#[test]
fn down_then_tab_move_the_mark() {
    let f = seeded();
    let mut app = app_of(&f);
    assert!(selected_line(&app).contains("QST-0001"));
    assert_eq!(app.handle(Action::Down), Flow::Continue);
    assert!(selected_line(&app).contains("MIS-0003"));
    assert_eq!(app.handle(Action::Tab), Flow::Continue);
    assert_eq!(app.selection.section, Section::Running);
    // A running row is the session, shown under its mission.
    assert!(selected_line(&app).contains("MIS-0001"));
}

#[test]
fn enter_opens_the_detail_of_a_question_with_show_and_esc_goes_back() {
    let f = seeded();
    let mut app = app_of(&f);
    let show = f.here(|| {
        app.handle(Action::Enter);
        crate::read::show("QST-0001").expect("show").text()
    });
    let screen = drawn(&app);
    for line in show.lines() {
        assert!(screen.contains(line.trim()), "{line:?} missing:\n{screen}");
    }
    // The acts stay with their commands, which the detail names.
    assert!(screen.contains("minifactory answer QST-0001"), "{screen}");
    assert!(!screen.contains("DONE · "), "{screen}");
    app.handle(Action::Esc);
    let screen = drawn(&app);
    assert!(screen.contains("DONE · 1"), "{screen}");
    assert!(selected_line(&app).contains("QST-0001"), "{screen}");
}

#[test]
fn enter_on_a_mission_shows_the_text_of_board() {
    let f = seeded();
    let mut app = app_of(&f);
    app.handle(Action::Tab);
    app.handle(Action::Tab);
    assert_eq!(app.selection.section, Section::Queued);
    let board = f.here(|| {
        app.handle(Action::Enter);
        crate::read::board_in(&f.store, "MIS-0006")
            .expect("board")
            .text()
    });
    let screen = drawn(&app);
    for line in board.lines().take(6) {
        assert!(screen.contains(line.trim()), "{line:?} missing:\n{screen}");
    }
}

#[test]
fn each_key_asks_for_its_action_and_nothing_else_is_bound() {
    for (event, expected) in [
        (key(KeyCode::Up), Some(Action::Up)),
        (key(KeyCode::Down), Some(Action::Down)),
        (key(KeyCode::Tab), Some(Action::Tab)),
        (key(KeyCode::Enter), Some(Action::Enter)),
        (key(KeyCode::Esc), Some(Action::Esc)),
        (key(KeyCode::Char('r')), Some(Action::Refresh)),
        (key(KeyCode::Char('q')), Some(Action::Quit)),
        (ctrl_c(), Some(Action::Quit)),
        (key(KeyCode::Char('c')), None),
        (key(KeyCode::Char('x')), None),
        (key(KeyCode::Left), None),
    ] {
        assert_eq!(action(event), expected, "{event:?}");
    }
    let release = KeyEvent {
        code: KeyCode::Char('q'),
        modifiers: KeyModifiers::NONE,
        kind: KeyEventKind::Release,
        state: KeyEventState::NONE,
    };
    assert_eq!(action(release), None);
}

#[test]
fn q_and_ctrl_c_quit_and_r_asks_for_a_reading() {
    let f = seeded();
    let mut app = app_of(&f);
    assert_eq!(app.handle(Action::Quit), Flow::Quit);
    assert_eq!(app.handle(Action::Refresh), Flow::Reread);
}

#[test]
fn a_question_asked_between_two_reads_appears_on_the_next_one() {
    let f = seeded();
    let mut app = app_of(&f);
    let before = drawn(&app);
    assert!(!before.contains("Second question"), "{before}");
    let session = minifactory_model::SessionId::new(1);
    f.ask(
        minifactory_model::MissionId::new(2),
        session,
        "Second question",
    );
    // Not before the reading.
    assert!(!drawn(&app).contains("Second question"));
    app.refresh(read(&f.store, f.now).expect("reads"));
    let after = drawn(&app);
    assert!(after.contains("Second question"), "{after}");
    assert!(after.contains("QST-0002"), "{after}");
}

/// A world that only reads, through `read`.
struct Reads<F>(F);

impl<F: FnMut(Timestamp) -> Result<super::model::Snapshot, crate::failure::Failure>> World
    for Reads<F>
{
    fn read(&mut self, now: Timestamp) -> Result<super::model::Snapshot, crate::failure::Failure> {
        (self.0)(now)
    }

    fn carry(&mut self, _act: &super::act::Act) -> anyhow::Result<crate::output::Output> {
        Err(anyhow::anyhow!("this world does not act"))
    }

    fn raised(&self) -> crate::session::Raised {
        crate::session::Raised::NONE
    }
}

pub(super) struct Script(pub(super) VecDeque<Next>);

impl Input for Script {
    fn next(&mut self, _wait: Duration) -> io::Result<Next> {
        Ok(self
            .0
            .pop_front()
            // Ctrl-C ends the view in every mode, which `q` does not in the input line.
            .unwrap_or(Next::Key(ctrl_c())))
    }
}

#[test]
fn the_loop_reads_again_when_the_wait_runs_out_and_on_r() {
    let f = seeded();
    let mut terminal = Terminal::new(TestBackend::new(110, 36)).expect("terminal");
    let mut reads = 0_u32;
    let mut input = Script(VecDeque::from([
        Next::Timeout,
        Next::Key(key(KeyCode::Char('r'))),
        Next::Other,
        Next::Key(key(KeyCode::Char('q'))),
    ]));
    let mut read_now = |now: Timestamp| {
        reads += 1;
        read(&f.store, now)
    };
    event_loop(&mut terminal, &mut input, &mut Reads(&mut read_now), false).expect("quits");
    // The first reading, then the timeout, then `r`; a resize reads nothing.
    assert_eq!(reads, 3);
}

#[test]
fn ctrl_c_ends_the_loop() {
    let f = seeded();
    let mut terminal = Terminal::new(TestBackend::new(110, 36)).expect("terminal");
    let mut input = Script(VecDeque::from([Next::Key(ctrl_c())]));
    let mut read_now = |now: Timestamp| read(&f.store, now);
    event_loop(&mut terminal, &mut input, &mut Reads(&mut read_now), false).expect("quits");
}

#[test]
fn an_error_from_the_store_ends_the_loop_with_that_error() {
    let f = seeded();
    let mut terminal = Terminal::new(TestBackend::new(110, 36)).expect("terminal");
    let mut input = Script(VecDeque::from([Next::Timeout, Next::Timeout]));
    let mut calls = 0;
    let mut read_now = |now: Timestamp| {
        calls += 1;
        if calls == 1 {
            read(&f.store, now)
        } else {
            Err(crate::failure::Failure::new(
                "cannot read",
                "store gone",
                None,
            ))
        }
    };
    let err =
        event_loop(&mut terminal, &mut input, &mut Reads(&mut read_now), false).expect_err("fails");
    assert!(err.to_string().contains("store gone"), "{err}");
}

const ENTER_SCREEN: &str = "\x1b[?1049h";
const LEAVE_SCREEN: &str = "\x1b[?1049l";
const SHOW_CURSOR: &str = "\x1b[?25h";

pub(super) fn restored(out: &[u8]) -> bool {
    let text = String::from_utf8_lossy(out);
    match (text.rfind(ENTER_SCREEN), text.rfind(LEAVE_SCREEN)) {
        (Some(entered), Some(left)) => entered < left && text.contains(SHOW_CURSOR),
        _ => false,
    }
}

#[test]
fn leave_writes_what_puts_the_terminal_back() {
    let mut out = Vec::new();
    leave(&mut out).expect("writes");
    let text = String::from_utf8(out).expect("utf8");
    assert!(text.contains(LEAVE_SCREEN), "{text:?}");
    assert!(text.contains(SHOW_CURSOR), "{text:?}");
}

#[test]
fn the_terminal_is_restored_after_a_result_an_error_and_a_panic() {
    let mut out = Vec::new();
    let value = scoped(&mut out, false, |_| Ok(7)).expect("ok");
    assert_eq!(value, 7);
    assert!(restored(&out), "{out:?}");

    let mut out = Vec::new();
    let err = scoped(&mut out, false, |_| -> anyhow::Result<()> {
        Err(anyhow::anyhow!("the store failed"))
    })
    .expect_err("fails");
    assert!(err.to_string().contains("the store failed"));
    assert!(restored(&out), "{out:?}");

    let mut out = Vec::new();
    let panicked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        scoped(&mut out, false, |_| -> anyhow::Result<()> {
            panic!("boom")
        })
    }));
    assert!(panicked.is_err(), "the panic goes on after the restore");
    assert!(restored(&out), "{out:?}");
}

pub(super) fn refs(f: &Fixture) -> String {
    let output = Command::new("git")
        .args(["for-each-ref", "--format=%(refname) %(objectname)"])
        .current_dir(f.store.workdir().expect("workdir"))
        .output()
        .expect("git");
    assert!(output.status.success());
    String::from_utf8(output.stdout).expect("utf8")
}

#[test]
fn a_scripted_session_of_keys_writes_nothing_to_the_store() {
    let f = seeded();
    let before = refs(&f);
    assert!(before.contains("refs/minifactory/"), "{before}");
    let mut terminal = Terminal::new(TestBackend::new(110, 36)).expect("terminal");
    let mut input = Script(VecDeque::from(
        [
            KeyCode::Down,
            KeyCode::Tab,
            KeyCode::Enter,
            KeyCode::Esc,
            KeyCode::Tab,
            KeyCode::Tab,
            KeyCode::Enter,
            KeyCode::Esc,
            KeyCode::Char('r'),
            KeyCode::Up,
        ]
        .map(|code| Next::Key(key(code))),
    ));
    let mut read_now = |now: Timestamp| read(&f.store, now);
    f.here(|| event_loop(&mut terminal, &mut input, &mut Reads(&mut read_now), false))
        .expect("quits");
    assert_eq!(refs(&f), before);
}
