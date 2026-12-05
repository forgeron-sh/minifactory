//! MIS-0043 milestone 4: the screen, on ratatui's test backend and scripted keys.

use std::cell::Cell;
use std::collections::VecDeque;
use std::io;
use std::path::Path;
use std::process::Command;
use std::rc::Rc;
use std::time::Duration;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use minifactory_model::{
    Decision, DecisionId, Declaration, Finding, FixEvent, FixId, FixItem, Timestamp,
};
use minifactory_store::Record;
use ratatui::Terminal;
use ratatui::backend::{CrosstermBackend, TestBackend};
use ratatui::style::Color;

use super::model::read_all;
use super::projects::Project;
use super::screen::{Screen, overview_loop};
use crate::session::Raised;
use crate::view::project_tests::{AGENT, AGENT_WITH_MODELS, Repo};
use crate::view::tests::{Fixture, seeded};
use crate::view::{Exit, Input, Next, scoped};

const CONFIRM: &str =
    "Quit minifactory view --all? Ctrl-C again or y to quit, any other key to stay.";

/// A refusal that opens a round with `items`, or none after the last round.
fn not_valid(items: Vec<FixItem>) -> Declaration {
    Declaration::NotValid {
        fixes: items.iter().map(|item| item.id).collect(),
        findings: items
            .into_iter()
            .map(|item| Finding {
                title: item.title,
                body: item.body,
            })
            .collect(),
    }
}

fn key(code: KeyCode) -> Next {
    Next::Key(KeyEvent::new(code, KeyModifiers::NONE))
}

fn ch(c: char) -> Next {
    key(KeyCode::Char(c))
}

fn ctrl_c() -> Next {
    Next::Key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL))
}

/// One step of a script: a key, a wait that runs out, or something done to a store first.
enum Step<'a> {
    Next(Next),
    Do(Box<dyn FnMut() + 'a>),
}

impl<'a> From<Next> for Step<'a> {
    fn from(next: Next) -> Self {
        Self::Next(next)
    }
}

/// Plays its steps, then raises TERM: the loop ends with the screen it last drew.
struct Script<'a> {
    steps: VecDeque<Step<'a>>,
    ended: Rc<Cell<bool>>,
}

impl Input for Script<'_> {
    fn next(&mut self, _wait: Duration) -> io::Result<Next> {
        loop {
            match self.steps.pop_front() {
                Some(Step::Next(next)) => return Ok(next),
                Some(Step::Do(mut act)) => act(),
                None => {
                    self.ended.set(true);
                    return Ok(Next::Other);
                }
            }
        }
    }
}

pub struct Played {
    pub exit: Exit,
    pub screen: String,
}

fn screen_of(terminal: &Terminal<TestBackend>) -> String {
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

fn play_steps(projects: &[Project], steps: Vec<Step<'_>>) -> Played {
    let ended = Rc::new(Cell::new(false));
    let mut input = Script {
        steps: steps.into(),
        ended: Rc::clone(&ended),
    };
    let mut terminal = Terminal::new(TestBackend::new(200, 40)).expect("terminal");
    let raised = || {
        if ended.get() {
            Raised::TERM
        } else {
            Raised::NONE
        }
    };
    let exit = overview_loop(
        &mut terminal,
        &mut input,
        projects,
        &Err(String::new()),
        &raised,
    )
    .expect("ends");
    Played {
        exit,
        screen: screen_of(&terminal),
    }
}

fn play(projects: &[Project], keys: Vec<Next>) -> Played {
    play_steps(projects, keys.into_iter().map(Step::Next).collect())
}

fn project(name: &str, path: &Path) -> Project {
    Project {
        name: name.to_owned(),
        path: path.to_path_buf(),
    }
}

/// `seeded()` and a proposed decision, and a mission in problem: every kind an act key is
/// bound to in `view`.
fn acting() -> Fixture {
    let f = seeded();
    let decision = f
        .store
        .allocate::<DecisionId>(crate::drive::role_of(crate::actor::Actor::Human))
        .expect("id");
    f.store
        .append::<Decision>(
            decision,
            None,
            &Record::Created(Decision::new(decision, "Use X")),
            crate::drive::role_of(crate::actor::Actor::Human),
        )
        .expect("decision");
    let (problem, milestones) = f.mission("In problem", 1);
    f.to_review(problem, &milestones);
    for round in 1..=minifactory_model::MAX_FIX_ROUNDS {
        let item = f
            .store
            .allocate::<FixId>(crate::drive::role_of(crate::actor::Actor::Human))
            .expect("id");
        let finding =
            FixItem::new(item, problem, round, format!("finding {round}")).with_body("a finding\n");
        f.declare(
            problem,
            vec![
                not_valid(vec![finding]),
                Declaration::Fix(FixEvent::Started { item }),
                Declaration::Fix(FixEvent::Done {
                    item,
                    at: Timestamp::from_unix_seconds(20),
                }),
            ],
        );
    }
    f.declare(problem, vec![not_valid(Vec::new())]);
    f
}

/// alpha (readable, rich), gone (no such path), beta (readable, a draft).
struct Three {
    alpha: Fixture,
    beta: Fixture,
    gone: std::path::PathBuf,
    _dir: tempfile::TempDir,
}

impl Three {
    fn new() -> Self {
        let dir = tempfile::tempdir().expect("tempdir");
        let beta = Fixture::empty();
        beta.mission("Beta draft", 1);
        Self {
            alpha: acting(),
            gone: dir.path().join("gone"),
            beta,
            _dir: dir,
        }
    }

    fn projects(&self) -> Vec<Project> {
        vec![
            project("alpha", self.alpha.path()),
            project("gone", &self.gone),
            project("beta", self.beta.path()),
        ]
    }
}

fn repo_name(f: &Fixture) -> String {
    f.path()
        .file_name()
        .expect("name")
        .to_string_lossy()
        .into_owned()
}

/// What the server of the project at `path` has written so far: its sync id moves with
/// every write.
fn refs(path: &Path) -> String {
    let store = crate::state::Store::open(path).expect("opens");
    let id = store
        .client()
        .expect("a server")
        .sync_id()
        .expect("its sync id");
    id.to_string()
}

fn line_with<'a>(screen: &'a str, needle: &str) -> &'a str {
    screen
        .lines()
        .find(|line| line.contains(needle))
        .unwrap_or_else(|| panic!("no line with {needle:?} in\n{screen}"))
}

/// The status line: the one above the footer.
fn status(screen: &str) -> &str {
    screen.lines().rev().nth(1).unwrap_or("")
}

fn at_overview(screen: &str) -> bool {
    screen.contains("minifactory view --all")
}

#[test]
fn the_screen_draws_the_header_one_line_per_project_with_an_unreadable_one_and_the_keys() {
    let three = Three::new();
    let projects = three.projects();
    let played = play(&projects, Vec::new());
    assert_eq!(played.exit, Exit::Signal(143));
    let screen = played.screen;
    let header = screen.lines().next().expect("header");
    assert!(header.contains("minifactory view --all"), "{header}");
    assert!(header.contains("3 projects"), "{header}");
    assert!(header.contains("read 20"), "{header}");
    let lines = read_all(&projects, three.alpha.now);
    let positions: Vec<usize> = lines
        .iter()
        .map(|line| {
            // The counts are read at the loop's own clock, the words are the line's.
            let text = line.text();
            screen
                .find(&text)
                .unwrap_or_else(|| panic!("{text:?} missing in\n{screen}"))
        })
        .collect();
    assert!(
        positions.windows(2).all(|pair| pair[0] < pair[1]),
        "file order"
    );
    assert!(
        line_with(&screen, "gone").contains("unreadable: "),
        "{screen}"
    );
    let footer = screen.lines().last().expect("footer");
    for key in ["↑↓ move", "⏎ open", "r read now", "q quit"] {
        assert!(footer.contains(key), "{key} in {footer}");
    }
}

#[test]
fn one_project_is_said_in_the_singular() {
    let f = seeded();
    let played = play(&[project("only", f.path())], Vec::new());
    assert!(played.screen.contains("1 project"), "{}", played.screen);
    assert!(!played.screen.contains("1 projects"), "{}", played.screen);
}

/// The screen of `lines` after `keys`, drawn at 120×40 with or without colour.
fn drawn(lines: Vec<super::model::Line>, keys: &[KeyCode], colour: bool) -> Terminal<TestBackend> {
    let mut screen = Screen::new(lines, Timestamp::from_unix_seconds(0));
    for code in keys {
        screen.press(KeyEvent::new(*code, KeyModifiers::NONE));
    }
    let mut terminal = Terminal::new(TestBackend::new(120, 40)).expect("terminal");
    terminal
        .draw(|frame| screen.draw_with(frame, colour))
        .expect("draws");
    terminal
}

/// The names of the project lines in reverse video: the selected one.
fn reversed_names(terminal: &Terminal<TestBackend>, names: &[&str]) -> Vec<String> {
    let text = screen_of(terminal);
    let buffer = terminal.backend().buffer();
    let mut found = Vec::new();
    for (y, line) in text.lines().enumerate() {
        let y = u16::try_from(y).expect("small");
        let reversed = (0..buffer.area.width).any(|x| {
            buffer[(x, y)]
                .style()
                .add_modifier
                .contains(ratatui::style::Modifier::REVERSED)
        });
        if reversed {
            found.extend(
                names
                    .iter()
                    .filter(|name| line.starts_with(**name))
                    .map(|name| (*name).to_owned()),
            );
        }
    }
    found
}

#[test]
fn up_and_down_move_the_selected_line_in_reverse_video_and_wrap() {
    let three = Three::new();
    let lines = read_all(&three.projects(), three.alpha.now);
    let marked = |keys: &[KeyCode]| {
        reversed_names(
            &drawn(lines.clone(), keys, false),
            &["alpha", "gone", "beta"],
        )
    };
    assert_eq!(marked(&[]), ["alpha"]);
    assert_eq!(marked(&[KeyCode::Down]), ["gone"]);
    assert_eq!(marked(&[KeyCode::Down, KeyCode::Down]), ["beta"]);
    assert_eq!(marked(&[KeyCode::Up]), ["beta"]);
    assert_eq!(
        marked(&[KeyCode::Down, KeyCode::Down, KeyCode::Down]),
        ["alpha"]
    );
}

#[test]
fn each_project_line_takes_its_marks_and_colours_from_the_states() {
    let three = Three::new();
    let lines = read_all(&three.projects(), three.alpha.now);
    let at = |terminal: &Terminal<TestBackend>, row: &str, needle: &str| {
        let text = screen_of(terminal);
        let (y, line) = text
            .lines()
            .enumerate()
            .find(|(_, line)| line.starts_with(row))
            .unwrap_or_else(|| panic!("no row {row}\n{text}"));
        let x = line
            .find(needle)
            .map(|byte| line[..byte].chars().count())
            .unwrap_or_else(|| panic!("no {needle} on {line}"));
        let cell = &terminal.backend().buffer()[(
            u16::try_from(x).expect("small"),
            u16::try_from(y).expect("small"),
        )];
        cell.style().fg.filter(|colour| *colour != Color::Reset)
    };
    let on = drawn(lines.clone(), &[KeyCode::Down, KeyCode::Down], true);
    // The running count and the strays are warning, an unreadable project danger.
    assert_eq!(at(&on, "alpha", "● 2 running"), Some(Color::Yellow));
    assert_eq!(at(&on, "gone", "✗ unreadable"), Some(Color::Red));
    // The waiting count has its diamond and no colour; the queue none.
    assert_eq!(at(&on, "alpha", "◆ 4 waiting"), None);
    assert_eq!(at(&on, "alpha", "1 queued"), None);
    // Without colour the same layout has none, and the glyphs stay.
    let off = drawn(lines, &[KeyCode::Down, KeyCode::Down], false);
    assert_eq!(at(&off, "alpha", "● 2 running"), None);
    assert_eq!(at(&off, "gone", "✗ unreadable"), None);
    assert!(screen_of(&off).contains("✗ unreadable"));
    assert_eq!(screen_of(&on), screen_of(&off));
}

#[test]
fn enter_opens_the_project_read_only_q_comes_back_and_q_quits() {
    let three = Three::new();
    let projects = three.projects();
    let opened = play(&projects, vec![key(KeyCode::Enter)]);
    let screen = &opened.screen;
    assert!(!screen.contains("view --all"), "{screen}");
    assert!(screen.contains(&repo_name(&three.alpha)), "{screen}");
    for word in [
        "Minifactory",
        "Inbox",
        "need you",
        "running",
        "queued",
        "done",
    ] {
        assert!(screen.contains(word), "{word}:\n{screen}");
    }
    assert!(screen.contains("read-only"), "{screen}");
    let back = play(&projects, vec![key(KeyCode::Enter), ch('q')]);
    assert!(at_overview(&back.screen), "{}", back.screen);
    assert_eq!(back.exit, Exit::Signal(143), "the overview still runs");
    let out = play(&projects, vec![key(KeyCode::Enter), ch('q'), ch('q')]);
    assert_eq!(out.exit, Exit::Quit);
    let out = play(&projects, vec![ch('q')]);
    assert_eq!(out.exit, Exit::Quit);
}

#[test]
fn an_opened_project_draws_no_selector_and_its_key_line_says_q_back() {
    // NB-0151: `q` goes back to the overview, and the key line says so; the project
    // selector is the view's own, and moving between projects stays the overview's.
    let three = Three::new();
    let projects = three.projects();
    let opened = play(&projects, vec![key(KeyCode::Enter)]);
    let keys = opened.screen.lines().last().unwrap_or_default().to_owned();
    assert!(keys.contains("q back"), "{keys}");
    assert!(!keys.contains("q quit"), "{keys}");
    let moved = play(
        &projects,
        vec![
            key(KeyCode::Enter),
            key(KeyCode::Tab),
            key(KeyCode::Up),
            key(KeyCode::Up),
        ],
    );
    assert!(!moved.screen.contains('⌄'), "{}", moved.screen);
    // The overview's own key line still says quit.
    let overview = play(&projects, Vec::new());
    let keys = overview
        .screen
        .lines()
        .last()
        .unwrap_or_default()
        .to_owned();
    assert!(keys.contains("quit"), "{keys}");
}

#[test]
fn the_second_project_opens_over_its_own_store() {
    let three = Three::new();
    let projects = three.projects();
    let opened = play(
        &projects,
        vec![key(KeyCode::Down), key(KeyCode::Down), key(KeyCode::Enter)],
    );
    assert!(
        opened.screen.contains(&repo_name(&three.beta)),
        "{}",
        opened.screen
    );
    assert!(!opened.screen.contains(&repo_name(&three.alpha)));
}

#[test]
fn ctrl_c_asks_once_and_a_second_ctrl_c_or_y_quits_and_any_other_key_stays() {
    let three = Three::new();
    let projects = three.projects();
    let before = refs(three.alpha.path());
    for opened in [false, true] {
        let start = if opened {
            vec![key(KeyCode::Enter)]
        } else {
            Vec::new()
        };
        let with = |more: Vec<Next>| {
            let mut keys = start.iter().map(clone_key).collect::<Vec<_>>();
            keys.extend(more);
            play(&projects, keys)
        };
        let asked = with(vec![ctrl_c()]);
        assert_eq!(
            asked.exit,
            Exit::Signal(143),
            "opened={opened}: still running"
        );
        assert!(
            at_overview(&asked.screen),
            "opened={opened}:\n{}",
            asked.screen
        );
        assert!(status(&asked.screen).contains(CONFIRM), "{}", asked.screen);
        assert_eq!(
            with(vec![ctrl_c(), ctrl_c()]).exit,
            Exit::Quit,
            "opened={opened}"
        );
        assert_eq!(
            with(vec![ctrl_c(), ch('y')]).exit,
            Exit::Quit,
            "opened={opened}"
        );
        for other in [
            key(KeyCode::Esc),
            ch('q'),
            ch('x'),
            key(KeyCode::Down),
            key(KeyCode::Enter),
        ] {
            let stayed = with(vec![ctrl_c(), other]);
            assert_eq!(stayed.exit, Exit::Signal(143), "opened={opened}");
            assert!(at_overview(&stayed.screen), "{}", stayed.screen);
            assert!(
                !stayed.screen.contains(CONFIRM),
                "line removed:\n{}",
                stayed.screen
            );
        }
        // Having stayed, the overview works as before: q quits at once.
        assert_eq!(
            with(vec![ctrl_c(), key(KeyCode::Esc), ch('q')]).exit,
            Exit::Quit
        );
    }
    assert_eq!(refs(three.alpha.path()), before, "nothing is written");
}

fn clone_key(next: &Next) -> Next {
    match next {
        Next::Key(key) => Next::Key(*key),
        Next::Timeout => Next::Timeout,
        Next::Other => Next::Other,
        Next::Hangup => Next::Hangup,
    }
}

#[test]
fn enter_on_an_unreadable_project_opens_nothing_and_shows_its_error_on_the_status_line() {
    let three = Three::new();
    let projects = three.projects();
    let played = play(&projects, vec![key(KeyCode::Down), key(KeyCode::Enter)]);
    assert_eq!(played.exit, Exit::Signal(143), "the overview runs on");
    assert!(at_overview(&played.screen), "{}", played.screen);
    let error = read_all(&projects, three.alpha.now)[1]
        .state
        .clone()
        .expect_err("unreadable");
    assert!(status(&played.screen).contains(&error), "{}", played.screen);
}

#[test]
fn every_act_key_pressed_in_an_opened_project_writes_nothing_anywhere() {
    let three = Three::new();
    let projects = three.projects();
    let before = (refs(three.alpha.path()), refs(three.beta.path()));
    assert_ne!(before.0, "0");
    let mut keys = vec![key(KeyCode::Enter)];
    for _ in 0..4 {
        for _ in 0..8 {
            for act in ['a', 'v', 'x', 'u', 'd', 'h', '1', 'y'] {
                keys.push(ch(act));
            }
            keys.extend([
                key(KeyCode::Enter),
                ch('y'),
                key(KeyCode::Esc),
                key(KeyCode::Down),
            ]);
        }
        keys.push(key(KeyCode::Tab));
    }
    let played = play(&projects, keys);
    assert_eq!(played.exit, Exit::Signal(143));
    assert!(!played.screen.contains("[y] run"), "{}", played.screen);
    assert!(
        !played.screen.contains("(Enter submits"),
        "{}",
        played.screen
    );
    assert_eq!((refs(three.alpha.path()), refs(three.beta.path())), before);
}

#[test]
fn an_error_while_a_project_is_open_comes_back_to_the_overview_with_the_error_on_the_status_line() {
    let three = Three::new();
    let projects = three.projects();
    let steps = vec![
        Step::Next(key(KeyCode::Enter)),
        Step::Do(Box::new(|| {
            super::model_tests::lose(&three.alpha, "MIS-0001")
        })),
        Step::Next(Next::Timeout),
    ];
    let played = play_steps(&projects, steps);
    assert_eq!(played.exit, Exit::Signal(143), "the overview runs on");
    assert!(at_overview(&played.screen), "{}", played.screen);
    assert!(
        status(&played.screen).contains("cannot read"),
        "{}",
        played.screen
    );
    // The other projects are still shown.
    assert!(
        line_with(&played.screen, "beta").contains("◆ 1 waiting"),
        "{}",
        played.screen
    );
}

#[test]
fn a_signal_ends_the_overview_opened_project_or_not_with_the_code_run_gives_and_gives_the_terminal_back()
 {
    let three = Three::new();
    let projects = three.projects();
    for (raised, code) in [(Raised::INT, 130), (Raised::TERM, 143), (Raised::HUP, 129)] {
        for opened in [false, true] {
            let mut out = Vec::new();
            let flag = Cell::new(!opened);
            let exit = scoped(&mut out, false, |out| {
                let mut terminal = Terminal::new(CrosstermBackend::new(out))
                    .map_err(|err| anyhow::anyhow!("{err}"))?;
                let steps = if opened {
                    vec![
                        Step::Next(key(KeyCode::Enter)),
                        Step::Do(Box::new(|| flag.set(true))),
                    ]
                } else {
                    Vec::new()
                };
                // The script runs out into redraws: only the signal ends the loop.
                let mut input = Script {
                    steps: steps.into(),
                    ended: Rc::new(Cell::new(false)),
                };
                let seen = || if flag.get() { raised } else { Raised::NONE };
                overview_loop(
                    &mut terminal,
                    &mut input,
                    &projects,
                    &Err(String::new()),
                    &seen,
                )
            })
            .expect("ends");
            assert_eq!(exit, Exit::Signal(code), "opened={opened}");
            let text = String::from_utf8_lossy(&out).into_owned();
            let entered = text.rfind("\x1b[?1049h").expect("entered");
            let left = text.rfind("\x1b[?1049l").expect("left");
            assert!(
                entered < left && text.contains("\x1b[?25h"),
                "terminal given back"
            );
        }
    }
}

#[test]
fn a_new_reading_on_the_clock_and_on_r_shows_what_changed_in_a_project() {
    for reread in [Next::Timeout, ch('r')] {
        let beta = Fixture::empty();
        beta.mission("Beta draft", 1);
        let projects = [project("beta", beta.path())];
        let steps = vec![
            Step::Do(Box::new(|| {
                beta.mission("Another draft", 1);
            })),
            Step::Next(reread),
        ];
        let played = play_steps(&projects, steps);
        assert!(
            line_with(&played.screen, "beta").contains("◆ 2 waiting"),
            "{}",
            played.screen
        );
    }
    // Without one of them the old count stays: nothing reads on its own.
    let beta = Fixture::empty();
    beta.mission("Beta draft", 1);
    let steps = vec![
        Step::Do(Box::new(|| {
            beta.mission("Another draft", 1);
        })),
        Step::Next(Next::Other),
    ];
    let played = play_steps(&[project("beta", beta.path())], steps);
    assert!(
        line_with(&played.screen, "beta").contains("◆ 1 waiting"),
        "{}",
        played.screen
    );
}

#[test]
fn a_detail_opened_in_a_project_that_is_not_the_process_directory_shows_that_projects_board() {
    let three = Three::new();
    let projects = three.projects();
    let board = crate::read::board_in(&three.alpha.store, "MIS-0006")
        .expect("board")
        .text();
    // The process directory is the other repository while the screen runs.
    let played = three.beta.here(|| {
        play(
            &projects,
            vec![
                key(KeyCode::Enter),
                // MIS-0006 is the second of the Ready column of the Missions board.
                ch('7'),
                key(KeyCode::Right),
                key(KeyCode::Down),
                key(KeyCode::Enter),
            ],
        )
    });
    // The ticket of MIS-0006 is the one of project alpha: its crumb and title come from the
    // snapshot, and its milestones are read from alpha's store, not from the directory the
    // screen runs in.
    let first = board.lines().nth(1).expect("a title line");
    let milestones: Vec<&str> = board
        .split_whitespace()
        .filter(|word| word.starts_with("MIL-"))
        .collect();
    assert!(!milestones.is_empty(), "{board}");
    for milestone in milestones {
        assert!(
            played.screen.contains(milestone),
            "{milestone} missing:\n{}",
            played.screen
        );
    }
    assert!(
        played.screen.contains("MIS-0006  Ready one") && first.contains("Ready one"),
        "{first:?} missing:\n{}",
        played.screen
    );
}

#[test]
fn a_hangup_ends_the_overview_and_a_project_opened_from_it() {
    let three = Three::new();
    let projects = three.projects();
    let at_top = play(&projects, vec![Next::Hangup, ch('q')]);
    assert_eq!(at_top.exit, Exit::Hangup);
    // Inside a project the view loop meets it first; the overview must end too.
    let inside = play(&projects, vec![key(KeyCode::Enter), Next::Hangup, ch('q')]);
    assert_eq!(inside.exit, Exit::Hangup);
}

/// `view --all`, Enter on `repo`, and `keys` after it: the screen the project shows, with
/// `agent.toml` where `repo` keeps it.
fn opened_with(repo: &Repo, keys: Vec<Next>) -> String {
    let projects = vec![Project {
        name: "alpha".to_owned(),
        path: repo.f.path().to_path_buf(),
    }];
    let mut steps: Vec<Step<'_>> = vec![key(KeyCode::Enter).into()];
    steps.extend(keys.into_iter().map(Step::from));
    let ended = Rc::new(Cell::new(false));
    let mut input = Script {
        steps: steps.into(),
        ended: Rc::clone(&ended),
    };
    let mut terminal = Terminal::new(TestBackend::new(200, 60)).expect("terminal");
    let raised = || {
        if ended.get() {
            Raised::TERM
        } else {
            Raised::NONE
        }
    };
    let agent = Ok(repo.agent(None));
    overview_loop(&mut terminal, &mut input, &projects, &agent, &raised).expect("ends");
    screen_of(&terminal)
}

// DEC-0076 has no Project page: `0` is Cost, not built yet, and the facts of the project
// are on the warning line under the project row.
#[test]
fn a_project_opened_from_view_all_without_init_has_no_project_page_and_warns_in_the_sidebar() {
    let repo = Repo::new();
    repo.agent(Some(AGENT));
    let screen = opened_with(&repo, vec![ch('0')]);
    assert!(screen.contains("0 Cost: not built yet"), "{screen}");
    assert!(!screen.contains("Configuration"), "{screen}");
    assert!(screen.contains("no authority"), "{screen}");
}

#[test]
fn a_project_opened_from_view_all_after_init_has_no_warning_line() {
    let repo = Repo::initialised("");
    repo.agent(Some(AGENT_WITH_MODELS));
    let screen = opened_with(&repo, vec![]);
    assert!(!screen.contains("no authority"), "{screen}");
    assert!(!screen.contains("unsent"), "{screen}");
}

#[test]
fn a_project_opened_from_view_all_without_authority_warns_on_row_4_of_the_sidebar() {
    let repo = Repo::new();
    repo.agent(Some(AGENT));
    let screen = opened_with(&repo, vec![]);
    // Row 4 of the sidebar, under the top margin of DEC-0081.
    let row = screen.lines().nth(5).unwrap_or_default();
    // The glyph is the Alert icon of the default icon set; no page is named after it.
    assert!(row.contains("no authority +4"), "{screen}");
    assert!(!row.contains("Project"), "{screen}");
}
