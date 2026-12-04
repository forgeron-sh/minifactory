//! MIS-0040 milestone 1: the acts, from a key to the record of the command, on a store
//! made as MIS-0038's tests make it. The loop is driven with scripted keys and a world
//! that carries acts out through the commands' own functions.

use std::collections::VecDeque;
use std::io;
use std::time::Duration;

use crossterm::event::{KeyCode, KeyEvent};
use minifactory_model::{
    Decision, DecisionId, DecisionStatus, Declaration, Finding, FixEvent, FixId, FixItem,
    MissionId, MissionSnapshot, MissionState, Question, QuestionId, Resolution, Role, Timestamp,
};
use minifactory_store::Record;
use ratatui::Terminal;
use ratatui::backend::TestBackend;

use super::act::Act;
use super::app::{App, Flow};
use super::look::Look;
use super::model::{Section, Snapshot, items, read};
use super::pages::{inbox, missions};
use super::screen_tests::{Script, ctrl_c, key, refs, screen_of};
use super::tests::{Fixture, seeded};
use super::{Input, Next, World, event_loop};
use crate::actor::Actor;
use crate::failure::Failure;
use crate::output::Output;
use crate::session::Raised;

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

/// `seeded()` and a proposed decision (DEC-0001), a mission in problem (MIS-0007) and a
/// validated mission that waits on nothing (MIS-0008), which is queued.
pub(super) fn acting() -> Fixture {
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
    let (ready, _) = f.mission("Ready one", 1);
    f.declare(ready, vec![Declaration::Validate]);
    f
}

pub(super) struct Seen<'a> {
    pub(super) f: &'a Fixture,
    pub(super) actor: Actor,
    /// The signals the process has caught.
    pub(super) raised: Raised,
    /// What it has caught once an act has been carried out.
    pub(super) after_carry: Raised,
}

impl World for Seen<'_> {
    fn read(&mut self, now: Timestamp) -> Result<Snapshot, Failure> {
        read(&self.f.store, now)
    }

    fn carry(&mut self, act: &Act) -> anyhow::Result<Output> {
        let result = act.run(&self.f.store, self.actor);
        if !self.after_carry.is_empty() {
            self.raised = self.after_carry;
        }
        result
    }

    fn raised(&self) -> Raised {
        self.raised
    }

    /// Never the real `view.toml` of whoever runs the tests.
    fn settings(&mut self, _snapshot: &Snapshot) -> super::settings::Settings {
        super::settings::Settings::in_memory()
    }
}

pub(super) fn k(c: char) -> KeyEvent {
    key(KeyCode::Char(c))
}

pub(super) fn typed(text: &str) -> Vec<KeyEvent> {
    text.chars().map(k).collect()
}

/// The keys that put the selection on `id`, from the start of the view: on Inbox for what
/// waits (`Section::Waiting`), on the board of Missions for every other section.
pub(super) fn goto(f: &Fixture, section: Section, id: &str) -> Vec<KeyEvent> {
    let snapshot = read(&f.store, f.now).expect("reads");
    match section {
        Section::Waiting => {
            let row = inbox(&snapshot, f.now)
                .iter()
                .position(|row| row.id == id)
                .unwrap_or_else(|| panic!("{id} is not in the Inbox"));
            let mut keys = typed("2");
            keys.extend(std::iter::repeat_n(key(KeyCode::Down), row));
            keys
        }
        Section::Running | Section::Queued | Section::Done => {
            let columns = missions(&snapshot, f.now);
            if columns.last().is_some_and(|cards| !cards.is_empty()) {
                // An abandoned mission keeps the board off: the page shows the list.
                let at = columns
                    .iter()
                    .flatten()
                    .position(|card| card.id == id)
                    .unwrap_or_else(|| panic!("{id} is not on the Missions list"));
                let mut keys = typed("7");
                keys.extend(std::iter::repeat_n(key(KeyCode::Down), at));
                return keys;
            }
            let (col, row) = columns
                .iter()
                .enumerate()
                .find_map(|(col, cards)| {
                    cards
                        .iter()
                        .position(|card| card.id == id)
                        .map(|row| (col, row))
                })
                .unwrap_or_else(|| panic!("{id} is not on the Missions board"));
            let mut keys = typed("7");
            keys.extend(std::iter::repeat_n(key(KeyCode::Right), col));
            keys.extend(std::iter::repeat_n(key(KeyCode::Down), row));
            keys
        }
    }
}

/// Plays `keys` in the loop as `actor` and returns the last screen drawn.
pub(super) fn play_as(f: &Fixture, actor: Actor, read_only: bool, keys: Vec<KeyEvent>) -> String {
    let mut terminal = Terminal::new(TestBackend::new(200, 40)).expect("terminal");
    let mut input = Script(keys.into_iter().map(Next::Key).collect());
    let mut world = Seen {
        f,
        actor,
        raised: Raised::NONE,
        after_carry: Raised::NONE,
    };
    event_loop(&mut terminal, &mut input, &mut world, read_only).expect("quits");
    screen_of(&terminal)
}

pub(super) fn play(f: &Fixture, keys: Vec<KeyEvent>) -> String {
    play_as(f, Actor::Human, false, keys)
}

pub(super) fn cat(parts: Vec<Vec<KeyEvent>>) -> Vec<KeyEvent> {
    parts.into_iter().flatten().collect()
}

pub(super) const ENTER: KeyCode = KeyCode::Enter;
pub(super) const ESC: KeyCode = KeyCode::Esc;

/// The keys of each act, from the start of the screen to its `y`.
pub(super) fn act_keys(f: &Fixture) -> Vec<(&'static str, Vec<KeyEvent>)> {
    let waiting = |id: &str| goto(f, Section::Waiting, id);
    vec![
        (
            "answer",
            cat(vec![
                waiting("QST-0001"),
                typed("a"),
                typed("ship it"),
                vec![key(ENTER)],
            ]),
        ),
        ("ready", cat(vec![waiting("MIS-0005"), typed("v")])),
        ("accept", cat(vec![waiting("DEC-0001"), typed("v")])),
        ("reject", cat(vec![waiting("DEC-0001"), typed("x")])),
        ("release", cat(vec![waiting("MIS-0003"), typed("u")])),
        ("done", cat(vec![waiting("MIS-0007"), typed("v")])),
        ("abandoned", cat(vec![waiting("MIS-0007"), typed("x")])),
        (
            "hold",
            cat(vec![
                goto(f, Section::Queued, "MIS-0008"),
                typed("h"),
                typed("no budget"),
                vec![key(ENTER)],
            ]),
        ),
    ]
}

pub(super) fn state_of(f: &Fixture, id: u32) -> MissionState {
    f.store
        .read::<MissionSnapshot>(MissionId::new(id))
        .expect("reads")
        .expect("exists")
        .snapshot
        .state
}

pub(super) fn decision_status(f: &Fixture) -> DecisionStatus {
    f.store
        .read::<Decision>(DecisionId::new(1))
        .expect("reads")
        .expect("exists")
        .snapshot
        .status
}

pub(super) fn with_y(mut keys: Vec<KeyEvent>) -> Vec<KeyEvent> {
    keys.push(k('y'));
    keys
}

#[test]
fn answering_from_the_view_records_the_answer_of_the_command() {
    let f = acting();
    let keys = with_y(act_keys(&f).remove(0).1);
    let screen = play(&f, keys);
    let question = f
        .store
        .read::<Question>(QuestionId::new(1))
        .expect("reads")
        .expect("exists")
        .snapshot;
    assert_eq!(question.answer.expect("answered").text, "ship it");
    assert!(screen.contains("QST-0001 answered"), "{screen}");
}

#[test]
fn validating_accepting_rejecting_releasing_resolving_and_holding_record_their_commands() {
    for name in [
        "ready",
        "accept",
        "reject",
        "release",
        "done",
        "abandoned",
        "hold",
    ] {
        let f = acting();
        let keys = act_keys(&f)
            .into_iter()
            .find(|(n, _)| *n == name)
            .expect(name)
            .1;
        let screen = play(&f, with_y(keys));
        match name {
            "ready" => assert_eq!(state_of(&f, 5), MissionState::Ready, "{screen}"),
            "accept" => assert_eq!(decision_status(&f), DecisionStatus::Accepted, "{screen}"),
            "reject" => assert_eq!(decision_status(&f), DecisionStatus::Rejected, "{screen}"),
            "release" => assert_ne!(state_of(&f, 3), MissionState::Held, "{screen}"),
            "done" => assert_eq!(state_of(&f, 7), MissionState::Done, "{screen}"),
            "abandoned" => assert_eq!(state_of(&f, 7), MissionState::Abandoned, "{screen}"),
            "hold" => {
                let held = f
                    .store
                    .read::<MissionSnapshot>(MissionId::new(8))
                    .expect("reads")
                    .expect("exists")
                    .snapshot
                    .held
                    .expect("held");
                assert_eq!(held.reason, "no budget");
                assert_eq!(held.next, "minifactory mission release MIS-0008");
            }
            other => panic!("{other}"),
        }
    }
}

#[test]
fn the_panel_holds_the_first_line_of_the_commands_output() {
    let expected = [
        ("ready", "mission MIS-0005 ready Draft one"),
        ("accept", "decision DEC-0001 accepted Use X"),
        ("reject", "decision DEC-0001 rejected Use X"),
        ("done", "mission MIS-0007 done In problem"),
        ("abandoned", "mission MIS-0007 abandoned In problem"),
        ("hold", "mission MIS-0008 held no budget"),
    ];
    for (name, line) in expected {
        // The rows wait in the order of their commits: the keys are made for this store.
        let f = acting();
        let keys = act_keys(&f)
            .into_iter()
            .find(|(n, _)| *n == name)
            .expect(name)
            .1;
        let screen = play(&f, with_y(keys));
        assert!(screen.contains(line), "{name}: {line:?} missing:\n{screen}");
    }
}

#[test]
fn the_command_line_of_each_act() {
    let id = |s: &str| s.to_owned();
    for (act, line) in [
        (
            Act::Answer {
                id: id("QST-0001"),
                text: id("yes"),
            },
            "minifactory answer QST-0001 \"yes\"",
        ),
        (
            Act::Answer {
                id: id("QST-0001"),
                text: id("say \"hi\" $HOME `x` \\"),
            },
            "minifactory answer QST-0001 \"say \\\"hi\\\" \\$HOME \\`x\\` \\\\\"",
        ),
        (
            Act::Ready { id: id("MIS-0005") },
            "minifactory mission ready MIS-0005",
        ),
        (
            Act::Accept { id: id("DEC-0001") },
            "minifactory decision accept DEC-0001",
        ),
        (
            Act::Reject { id: id("DEC-0001") },
            "minifactory decision reject DEC-0001",
        ),
        (
            Act::Release { id: id("MIS-0003") },
            "minifactory mission release MIS-0003",
        ),
        (
            Act::Resolve {
                id: id("MIS-0007"),
                resolution: Resolution::Done,
            },
            "minifactory mission resolve MIS-0007 done",
        ),
        (
            Act::Resolve {
                id: id("MIS-0007"),
                resolution: Resolution::Abandoned,
            },
            "minifactory mission resolve MIS-0007 abandoned",
        ),
        (
            Act::Hold {
                id: id("MIS-0008"),
                reason: id("no budget"),
            },
            "minifactory mission hold MIS-0008 \"no budget\" --next \"minifactory mission release MIS-0008\"",
        ),
    ] {
        assert_eq!(act.command(), line);
    }
}

/// What the tables of DEC-0028 and DEC-0098 bind to an item of `acting()`, by what it is,
/// wherever it is picked: a mission's keys follow its state and its live session.
pub(super) fn bound(id: &str) -> &'static str {
    match id {
        "QST-0001" => "a",
        "DEC-0001" => "vx",
        // Ready, with a live session: it can be held, not abandoned.
        "MIS-0001" => "h",
        // Ready, and in review with a stale session, which does not stop an abandon.
        "MIS-0002" | "MIS-0006" | "MIS-0008" => "hx",
        "MIS-0003" => "ux",
        "MIS-0005" => "vx",
        "MIS-0007" => "vx",
        _ => "",
    }
}

// `d` is the deletion of a view, never an act (DEC-0082).
pub(super) const ACT_KEYS: &str = "avxuh";

pub(super) fn prompt_shown(screen: &str) -> bool {
    screen.contains("(Enter submits, Esc cancels)") || screen.contains("[y] run")
}

#[test]
fn a_key_acts_only_on_the_item_kind_and_page_it_names() {
    let f = acting();
    let before = refs(&f);
    let snapshot = read(&f.store, f.now).expect("reads");
    let mut seen = 0;
    for item in items(&snapshot, Section::Waiting, f.now) {
        for c in ACT_KEYS.chars() {
            let keys = cat(vec![
                goto(&f, Section::Waiting, &item.id),
                typed(&c.to_string()),
            ]);
            let screen = play(&f, keys);
            let expected = bound(&item.id).contains(c);
            assert_eq!(
                prompt_shown(&screen),
                expected,
                "Inbox {} key {c}:\n{screen}",
                item.id
            );
            seen += 1;
        }
    }
    // The mission acts of DEC-0028, from the board of Missions: every mission, every key.
    for card in missions(&snapshot, f.now).iter().flatten() {
        for c in ACT_KEYS.chars() {
            let keys = cat(vec![
                goto(&f, Section::Queued, &card.id),
                typed(&c.to_string()),
            ]);
            let screen = play(&f, keys);
            let expected = bound(&card.id).contains(c);
            assert_eq!(
                prompt_shown(&screen),
                expected,
                "Missions {} key {c}:\n{screen}",
                card.id
            );
            seen += 1;
        }
    }
    assert!(seen >= 60, "{seen}");
    assert_eq!(refs(&f), before, "a key without `y` writes nothing");
}

#[test]
fn esc_and_any_key_but_y_write_nothing() {
    let f = acting();
    let before = refs(&f);
    for (name, keys) in act_keys(&f) {
        let screen = play(&f, keys.clone());
        assert!(screen.contains("[y] run"), "{name} asks first:\n{screen}");
        for cancel in [key(ESC), k('n'), key(ENTER), k('x'), k('a'), k(' ')] {
            let mut played = keys.clone();
            played.push(cancel);
            let screen = play(&f, played);
            assert!(!screen.contains("[y] run"), "{name} {cancel:?}:\n{screen}");
            assert_eq!(refs(&f), before, "{name} {cancel:?}");
        }
    }
    // Esc in the input line, before the confirmation, writes nothing either.
    let screen = play(
        &f,
        cat(vec![
            goto(&f, Section::Waiting, "QST-0001"),
            typed("a"),
            typed("x"),
            vec![key(ESC)],
        ]),
    );
    assert!(!prompt_shown(&screen), "{screen}");
    assert_eq!(refs(&f), before);
}

#[test]
fn a_digit_fills_the_answer_the_agent_proposed_and_is_typed_where_it_cannot() {
    let go = |f: &Fixture| goto(f, Section::Waiting, "QST-0001");
    for (typing, expected) in [
        ("a2", "no"),
        ("a1", "yes"),
        ("a3", "3"),
        ("ax1", "x1"),
        ("a12", "yes2"),
        ("a0", "0"),
    ] {
        let f = acting();
        let keys = cat(vec![go(&f), typed(typing), vec![key(ENTER)], typed("y")]);
        play(&f, keys);
        let question = f
            .store
            .read::<Question>(QuestionId::new(1))
            .expect("reads")
            .expect("exists")
            .snapshot;
        assert_eq!(
            question.answer.expect("answered").text,
            expected,
            "{typing}"
        );
    }
}

#[test]
fn a_blank_answer_or_reason_is_refused_with_the_commands_error() {
    for blank in ["", "   "] {
        let f = acting();
        let before = refs(&f);
        let keys = cat(vec![
            goto(&f, Section::Waiting, "QST-0001"),
            typed("a"),
            typed(blank),
            vec![key(ENTER)],
            typed("y"),
        ]);
        let screen = play(&f, keys);
        assert!(screen.contains("an answer cannot be blank"), "{screen}");
        assert_eq!(refs(&f), before);

        let keys = cat(vec![
            goto(&f, Section::Queued, "MIS-0008"),
            typed("h"),
            typed(blank),
            vec![key(ENTER)],
            typed("y"),
        ]);
        let screen = play(&f, keys);
        assert!(screen.contains("the reason is blank"), "{screen}");
        assert_eq!(refs(&f), before);
    }
}

#[test]
fn an_agent_role_is_refused_by_every_gate_with_its_message() {
    const REFUSAL: &str = "is a human gate, which an agent session with a role never passes";
    for role in [
        Role::Coder,
        Role::Author,
        Role::Reviewer,
        Role::Fixer,
        Role::Steward,
    ] {
        let f = acting();
        let before = refs(&f);
        for (name, keys) in act_keys(&f) {
            let screen = play_as(&f, Actor::Agent(role), false, with_y(keys));
            assert!(screen.contains(REFUSAL), "{name} as {role}:\n{screen}");
            assert_eq!(refs(&f), before, "{name} as {role}");
        }
        // The acts of DEC-0098, and `h` on a running mission (MIS-0009).
        let f = every_state_and_the_ledger();
        let before = refs(&f);
        let mut cases = new_act_cases(&f);
        cases.push((
            "hold a running mission",
            cat(vec![
                goto(&f, Section::Queued, "MIS-0012"),
                typed("h"),
                typed("no budget"),
                vec![key(ENTER)],
            ]),
            Act::Hold {
                id: "MIS-0012".to_owned(),
                reason: "no budget".to_owned(),
            },
        ));
        for (name, keys, _) in cases {
            let screen = play_as(&f, Actor::Agent(role), false, with_y(keys));
            assert!(screen.contains(REFUSAL), "{name} as {role}:\n{screen}");
            assert_eq!(refs(&f), before, "{name} as {role}");
        }
    }
}

/// Yields keys, and runs a step between two of them.
enum Step<'a> {
    Key(KeyEvent),
    Do(Box<dyn FnMut() + 'a>),
}

struct Steps<'a>(VecDeque<Step<'a>>);

impl Input for Steps<'_> {
    fn next(&mut self, _wait: Duration) -> io::Result<Next> {
        loop {
            match self.0.pop_front() {
                Some(Step::Key(event)) => return Ok(Next::Key(event)),
                Some(Step::Do(mut step)) => step(),
                None => return Ok(Next::Key(ctrl_c())),
            }
        }
    }
}

/// The count the sidebar shows beside Inbox.
pub(super) fn waiting_count(screen: &str) -> String {
    screen
        .lines()
        .find_map(|line| {
            let side = line.split('│').next()?;
            side.contains("Inbox").then(|| {
                let digits: String = side
                    .trim_end()
                    .chars()
                    .rev()
                    .take_while(char::is_ascii_digit)
                    .collect::<Vec<_>>()
                    .into_iter()
                    .rev()
                    .collect();
                format!("Inbox {digits}")
            })
        })
        .unwrap_or_default()
}

#[test]
fn an_act_on_an_item_that_moved_shows_the_commands_error_then_the_new_state() {
    let f = seeded();
    // The Inbox counts records (DEC-0076): two missions and the question.
    assert_eq!(waiting_count(&play(&f, Vec::new())), "Inbox 3");
    let mut steps: VecDeque<Step<'_>> = cat(vec![
        goto(&f, Section::Waiting, "QST-0001"),
        typed("a"),
        typed("mine"),
        vec![key(ENTER)],
    ])
    .into_iter()
    .map(Step::Key)
    .collect();
    // The other command answers between the confirmation and `y`.
    steps.push_back(Step::Do(Box::new(|| {
        f.here(|| crate::question::answer("QST-0001", "theirs"))
            .expect("answered");
    })));
    steps.push_back(Step::Key(k('y')));
    let mut terminal = Terminal::new(TestBackend::new(200, 40)).expect("terminal");
    let mut world = Seen {
        f: &f,
        actor: Actor::Human,
        raised: Raised::NONE,
        after_carry: Raised::NONE,
    };
    event_loop(&mut terminal, &mut Steps(steps), &mut world, false).expect("quits");
    let screen = screen_of(&terminal);
    assert!(
        screen.contains("already answered"),
        "the command's own error:\n{screen}"
    );
    // The store was read again at once: the question no longer waits.
    assert_eq!(waiting_count(&screen), "Inbox 2");
    assert!(
        !screen.contains("? QST-0001"),
        "the answered question is listed:\n{screen}"
    );
    let question = f
        .store
        .read::<Question>(QuestionId::new(1))
        .expect("reads")
        .expect("exists")
        .snapshot;
    assert_eq!(question.answer.expect("answered").text, "theirs");
}

#[test]
fn y_carries_the_act_the_confirmation_showed_even_after_a_new_reading() {
    let f = acting();
    let mut app = App::new(read(&f.store, f.now).expect("reads")).with_look(Look::still());
    for event in goto(&f, Section::Waiting, "DEC-0001") {
        app.press(event);
    }
    assert_eq!(app.press(k('x')), Flow::Continue);
    // A new reading puts another item under the selection: the act keeps its own.
    f.mission("Another draft", 1);
    app.refresh(read(&f.store, f.now).expect("reads"));
    assert_eq!(
        app.press(k('y')),
        Flow::Carry(Act::Reject {
            id: "DEC-0001".to_owned()
        })
    );
    // Once carried, `y` is a key like another.
    assert_eq!(app.press(k('y')), Flow::Continue);
}

#[test]
fn act_keys_work_from_the_detail_on_the_item_it_shows() {
    let f = acting();
    let mut app = App::new(read(&f.store, f.now).expect("reads")).with_look(Look::still());
    for event in goto(&f, Section::Waiting, "DEC-0001") {
        app.press(event);
    }
    f.here(|| app.press(key(ENTER)));
    assert!(!app.tickets.is_empty());
    app.press(k('v'));
    assert_eq!(
        app.press(k('y')),
        Flow::Carry(Act::Accept {
            id: "DEC-0001".to_owned()
        })
    );
}

/// DEC-0025: a `done` mission whose merge failed is held as `done`. The queue carries
/// `done` missions for their merge, so the hold is offered on them and must round-trip.
#[test]
fn a_done_mission_in_queued_is_held_from_the_view_and_released_back_to_done() {
    let f = seeded();
    // Its merge is still to do: only then is a done mission queued.
    f.unmerge(MissionId::new(4));
    let done = MissionId::new(4);
    let hold = || {
        f.store
            .read::<MissionSnapshot>(done)
            .expect("reads")
            .expect("exists")
            .snapshot
            .held
    };
    assert_eq!(state_of(&f, 4), MissionState::Done);

    let mut app = App::new(read(&f.store, f.now).expect("reads")).with_look(Look::still());
    for event in goto(&f, Section::Queued, "MIS-0004") {
        app.press(event);
    }
    assert!(app.keys().contains(&('h', "hold")), "{:?}", app.keys());

    let keys = cat(vec![
        goto(&f, Section::Queued, "MIS-0004"),
        typed("h"),
        typed("merge failed"),
        vec![key(ENTER)],
    ]);
    play(&f, with_y(keys));
    assert_eq!(state_of(&f, 4), MissionState::Held);
    let held = hold().expect("held");
    assert_eq!(held.from, MissionState::Done);
    assert_eq!(held.reason, "merge failed");

    let keys = cat(vec![goto(&f, Section::Waiting, "MIS-0004"), typed("u")]);
    play(&f, with_y(keys));
    assert_eq!(state_of(&f, 4), MissionState::Done);
    assert_eq!(hold(), None);
    let snapshot = read(&f.store, f.now).expect("reads");
    let queued = items(&snapshot, Section::Queued, f.now);
    assert!(queued.iter().any(|item| item.id == "MIS-0004"));
}

/// MIS-0078 milestone 4: a raised alert is in the waiting section. MIS-0119: `v` is the
/// key that acknowledges it, and no other act key is bound for it.
#[test]
fn a_raised_alert_is_listed_in_waiting_and_v_acknowledges_it() {
    use minifactory_model::alert::Alert;
    use minifactory_model::note::{Level, NoteAuthor, NoteLink, NoteScope};
    use minifactory_model::{AlertId, EntityId};

    let f = seeded();
    let human = crate::drive::role_of(crate::actor::Actor::Human);
    let id = f.store.allocate::<AlertId>(human).expect("id");
    let alert = Alert::write(
        id,
        "Disk almost full",
        "",
        NoteScope::Project,
        NoteAuthor {
            role: human,
            session: None,
        },
        None,
        vec![NoteLink::Entity(EntityId::Mission(MissionId::new(1)))],
        Level::Critical,
        Timestamp::from_unix_seconds(5),
    )
    .expect("an alert");
    f.store
        .append::<Alert>(id, None, &Record::Created(alert), human)
        .expect("alert");

    let snapshot = read(&f.store, f.now).expect("reads");
    let rows = items(&snapshot, Section::Waiting, f.now);
    let row = rows
        .iter()
        .find(|row| row.id == "ALR-0001")
        .expect("the alert waits");
    assert!(row.text.contains("raised"), "{}", row.text);
    assert!(row.text.contains("Disk almost full"), "{}", row.text);

    let mut app = App::new(snapshot).with_look(Look::still());
    for event in goto(&f, Section::Waiting, "ALR-0001") {
        app.press(event);
    }
    assert_eq!(app.keys(), [('v', "acknowledge")]);
    // The keys of the other acts do nothing on it, in the list and in its detail.
    for _ in 0..2 {
        for c in ['x', 'a', 'h', 'u', 'd'] {
            assert!(matches!(app.press(k(c)), Flow::Continue), "{c}");
            assert_eq!(app.mode, super::app::Mode::Browse, "{c}");
            assert_eq!(app.keys(), [('v', "acknowledge")], "{c}");
        }
        app.press(key(ENTER));
    }
    // Nothing was carried out yet: the alert is raised still.
    let status = || {
        f.store
            .read::<Alert>(id)
            .expect("reads")
            .expect("exists")
            .snapshot
            .status
            .as_str()
    };
    assert_eq!(status(), "raised");
    play(
        &f,
        with_y(cat(vec![
            goto(&f, Section::Waiting, "ALR-0001"),
            typed("v"),
        ])),
    );
    assert_eq!(status(), "acknowledged");
}

/// MIS-0083 milestone 4, changed by MIS-0119: a draft initiative is a row of Needs you
/// that `v` activates and `x` abandons, while a draft mission keeps `v validate`.
#[test]
fn a_draft_initiative_binds_activate_and_abandon_while_a_draft_mission_keeps_validate() {
    let f = seeded();
    f.initiative("Typed notes", vec![]);
    let before = refs(&f);
    let snapshot = read(&f.store, f.now).expect("reads");
    let mut app = App::new(snapshot).with_look(Look::still());
    for event in goto(&f, Section::Waiting, "INI-0001") {
        app.press(event);
    }
    assert_eq!(app.keys(), [('v', "activate"), ('x', "abandon")]);
    for _ in 0..2 {
        for c in ['a', 'h', 'u', 'd', 'y'] {
            assert!(matches!(app.press(k(c)), Flow::Continue), "{c}");
            assert_eq!(app.mode, super::app::Mode::Browse, "{c}");
        }
        app.press(key(ENTER));
    }
    assert_eq!(refs(&f), before, "nothing is written before `y`");

    // Through the loop: `v` then `y` activates it, and no mission is validated.
    let screen = play(
        &f,
        with_y(cat(vec![
            goto(&f, Section::Waiting, "INI-0001"),
            typed("v"),
        ])),
    );
    assert!(screen.contains("initiative INI-0001 active"), "{screen}");
    assert!(!screen.contains("mission MIS-0005 ready"), "{screen}");
    assert_eq!(
        initiative_status(&f, 1),
        minifactory_model::InitiativeStatus::Active
    );
    assert_eq!(state_of(&f, 5), MissionState::Draft);

    // A draft mission selected the same way still offers `v`.
    let mut app = App::new(read(&f.store, f.now).expect("reads")).with_look(Look::still());
    for event in goto(&f, Section::Waiting, "MIS-0005") {
        app.press(event);
    }
    let keys = app.keys();
    assert!(keys.contains(&('v', "validate")), "{keys:?}");
}

/// The lines of the panel titled `title` on `screen`, without its frame, or none when no
/// panel with that title is shown. A line that did not fit is on several rows.
pub(super) fn panel_of(screen: &str, title: &str) -> Option<Vec<String>> {
    let lines: Vec<Vec<char>> = screen.lines().map(|line| line.chars().collect()).collect();
    let name: Vec<char> = format!(" {title} ").chars().collect();
    let (top, at) = lines.iter().enumerate().find_map(|(top, line)| {
        // The title sits on the top edge, right of its corner: the same words elsewhere
        // on the screen are not the panel.
        line.windows(name.len() + 1)
            .position(|window| matches!(window[0], '╭' | '+') && window[1..] == name[..])
            .map(|at| (top, at + 1))
    })?;
    let left = at.checked_sub(1)?;
    // The top edge runs on from the title to the corner on the right.
    let right =
        (at + name.len()..lines[top].len()).find(|x| !matches!(lines[top][*x], '─' | '-'))?;
    let wall = *lines.get(top + 1)?.get(left)?;
    let mut rows = Vec::new();
    for line in &lines[top + 1..] {
        if line.get(left) != Some(&wall) {
            break;
        }
        let row: String = line[left + 1..right.min(line.len())].iter().collect();
        rows.push(row.trim().to_owned());
    }
    Some(rows)
}

/// `acting()` with an authority: a remote is added, then recorded.
fn with_authority() -> Fixture {
    authority_on(acting())
}

fn authority_on(mut f: Fixture) -> Fixture {
    let added = std::process::Command::new("git")
        .args(["remote", "add", "origin", "/nonexistent/origin.git"])
        .current_dir(f.path())
        .status()
        .expect("git runs");
    assert!(added.success());
    // The store reads the remotes when it is opened.
    f.store = minifactory_store::Store::open(f.path()).expect("store opens");
    f.store.set_authority("origin").expect("an authority");
    f.store = minifactory_store::Store::open(f.path()).expect("store opens");
    assert_eq!(f.store.authority().as_deref(), Some("origin"));
    f
}

const ACCEPT: &str = "minifactory decision accept DEC-0001";
const UNCOMMITTED: &str = "note AGENTS.md is not committed: mission worktrees start from the base and see it once it is; git add AGENTS.md, then git commit";

fn accepting(f: &Fixture) -> Vec<KeyEvent> {
    with_y(cat(vec![goto(f, Section::Waiting, "DEC-0001"), typed("v")]))
}

#[test]
fn accepting_with_an_authority_shows_every_line_of_the_result_in_a_panel() {
    let f = with_authority();
    let screen = play(&f, accepting(&f));
    assert_eq!(
        panel_of(&screen, ACCEPT),
        Some(vec![
            "decision DEC-0001 accepted Use X".to_owned(),
            UNCOMMITTED.to_owned(),
            "unsent origin".to_owned(),
            "next minifactory sync".to_owned(),
        ]),
        "{screen}"
    );
}

#[test]
fn accepting_without_an_authority_shows_the_first_two_lines_only() {
    let f = acting();
    let screen = play(&f, accepting(&f));
    assert_eq!(
        panel_of(&screen, ACCEPT),
        Some(vec![
            "decision DEC-0001 accepted Use X".to_owned(),
            UNCOMMITTED.to_owned(),
        ]),
        "{screen}"
    );
}

#[test]
fn a_line_wider_than_the_panel_wraps_on_spaces_and_is_never_cut() {
    let f = with_authority();
    let mut terminal = Terminal::new(TestBackend::new(100, 40)).expect("terminal");
    let mut input = Script(accepting(&f).into_iter().map(Next::Key).collect());
    let mut world = Seen {
        f: &f,
        actor: Actor::Human,
        raised: Raised::NONE,
        after_carry: Raised::NONE,
    };
    event_loop(&mut terminal, &mut input, &mut world, false).expect("quits");
    let screen = screen_of(&terminal);
    let rows = panel_of(&screen, ACCEPT).expect("a panel");
    assert!(rows.len() > 4, "the note wraps:\n{screen}");
    assert_eq!(
        rows.join(" "),
        format!(
            "decision DEC-0001 accepted Use X {UNCOMMITTED} unsent origin next minifactory sync"
        ),
        "{screen}"
    );
}

#[test]
fn a_refused_act_shows_its_error_as_one_line() {
    let f = acting();
    let before = refs(&f);
    let Err(error) = (Act::Accept {
        id: "DEC-0001".to_owned(),
    })
    .run(&f.store, Actor::Agent(Role::Coder)) else {
        panic!("an agent never accepts");
    };
    let line = Failure::from_error(&error).to_string();
    assert_eq!(line.lines().count(), 1, "{line}");
    let screen = play_as(&f, Actor::Agent(Role::Coder), false, accepting(&f));
    let rows = panel_of(&screen, ACCEPT).expect("a panel");
    assert_eq!(rows.join(" "), line, "{screen}");
    assert_eq!(refs(&f), before);
}

#[test]
fn the_next_key_removes_the_panel_and_does_what_it_does_today() {
    let f = with_authority();
    let shown = play(&f, accepting(&f));
    assert!(panel_of(&shown, ACCEPT).is_some(), "{shown}");
    // `7` goes to Missions: the panel is gone and the page changed.
    let f = with_authority();
    let mut keys = accepting(&f);
    keys.extend(typed("7"));
    let screen = play(&f, keys);
    assert_eq!(panel_of(&screen, ACCEPT), None, "{screen}");
    assert!(screen.contains("Draft"), "the key acted:\n{screen}");
    // Any other key too, a cancelling `n` among them.
    let f = with_authority();
    let mut keys = accepting(&f);
    keys.push(k('n'));
    let screen = play(&f, keys);
    assert_eq!(panel_of(&screen, ACCEPT), None, "{screen}");
}

/// The seven acts bound today, each on the store of `acting()`.
fn the_seven_acts() -> Vec<Act> {
    let id = |text: &str| text.to_owned();
    vec![
        Act::Answer {
            id: id("QST-0001"),
            text: id("yes"),
        },
        Act::Ready { id: id("MIS-0005") },
        Act::Accept { id: id("DEC-0001") },
        Act::Reject { id: id("DEC-0001") },
        Act::Release { id: id("MIS-0003") },
        Act::Resolve {
            id: id("MIS-0007"),
            resolution: Resolution::Done,
        },
        Act::Hold {
            id: id("MIS-0008"),
            reason: id("no budget"),
        },
    ]
}

#[test]
fn each_act_ends_with_the_unsent_line_and_the_next_command_on_a_store_with_an_authority() {
    for act in the_seven_acts() {
        let plain = act.run(&acting().store, Actor::Human).expect("runs");
        let sent = act
            .run(&with_authority().store, Actor::Human)
            .expect("runs");
        // The time an act was written is the clock's, to the second.
        let untimed = |text: String| -> Vec<String> {
            text.lines()
                .map(|line| {
                    line.split(' ')
                        .filter(|word| !(word.ends_with('Z') && word.contains('T')))
                        .collect::<Vec<_>>()
                        .join(" ")
                })
                .collect()
        };
        let lines = untimed(plain.text());
        let sent = untimed(sent.text());
        // Without an authority neither line is there, with one both end the output.
        assert!(
            !lines.iter().any(|line| line.starts_with("unsent ")),
            "{act:?}"
        );
        assert!(
            !lines.iter().any(|line| line == "next minifactory sync"),
            "{act:?}"
        );
        let (head, tail) = sent.split_at(sent.len().saturating_sub(2));
        assert_eq!(tail, ["unsent origin", "next minifactory sync"], "{act:?}");
        assert_eq!(head.last(), lines.last(), "{act:?}");
        assert_eq!(head, &lines[..], "{act:?}");
    }
}

#[test]
fn a_panel_taller_than_the_content_shows_the_rows_that_fit_and_how_many_are_left() {
    let f = acting();
    let mut app = App::new(read(&f.store, f.now).expect("reads")).with_look(Look::still());
    let lines: Vec<String> = (1..=40).map(|n| format!("line {n}")).collect();
    app.show_panel("minifactory test".to_owned(), lines);
    let screen = screen_of(&super::shell_tests::render(&app, 100, 24, true));
    let rows = panel_of(&screen, "minifactory test").expect("a panel");
    assert_eq!(rows.first().map(String::as_str), Some("line 1"), "{screen}");
    let last = rows.last().expect("a row");
    let hidden: usize = last
        .strip_prefix('+')
        .and_then(|rest| rest.strip_suffix(" more"))
        .and_then(|n| n.parse().ok())
        .unwrap_or_else(|| panic!("the last row counts the rest: {last}\n{screen}"));
    assert_eq!(rows.len() - 1 + hidden, 40, "{screen}");
}

#[test]
fn the_panel_lists_the_warnings_of_a_result_after_its_lines() {
    let mut output = Output::new(
        vec!["first".to_owned(), "second".to_owned()],
        serde_json::json!({}),
    );
    output.warn("careful".to_owned());
    assert_eq!(
        super::act::result_lines(&Ok(output)),
        ["first", "second", "warning: careful"]
    );
}

/// MIS-0119 milestone 1: the seven acts of DEC-0098, as values.
#[test]
fn the_command_line_of_each_new_act() {
    let id = |s: &str| s.to_owned();
    for (act, line) in [
        (
            Act::Activate { id: id("INI-0001") },
            "minifactory initiative activate INI-0001",
        ),
        (
            Act::Finish { id: id("INI-0002") },
            "minifactory initiative done INI-0002",
        ),
        (
            Act::AbandonInitiative { id: id("INI-0001") },
            "minifactory initiative abandon INI-0001",
        ),
        (
            Act::Acknowledge { id: id("ALR-0001") },
            "minifactory note acknowledge ALR-0001",
        ),
        (
            Act::AcceptRisk { id: id("RSK-0001") },
            "minifactory note accept RSK-0001",
        ),
        (
            Act::Close { id: id("ALR-0002") },
            "minifactory note close ALR-0002",
        ),
        (
            Act::AbandonMission { id: id("MIS-0005") },
            "minifactory mission abandon MIS-0005",
        ),
    ] {
        assert_eq!(act.command(), line);
    }
}

fn initiative_status(f: &Fixture, id: u32) -> minifactory_model::InitiativeStatus {
    f.store
        .read::<minifactory_model::Initiative>(minifactory_model::InitiativeId::new(id))
        .expect("reads")
        .expect("exists")
        .snapshot
        .status
}

fn alert_status(f: &Fixture, id: u32) -> &'static str {
    f.store
        .read::<minifactory_model::alert::Alert>(minifactory_model::AlertId::new(id))
        .expect("reads")
        .expect("exists")
        .snapshot
        .status
        .as_str()
}

fn risk_status(f: &Fixture, id: u32) -> &'static str {
    f.store
        .read::<minifactory_model::risk::Risk>(minifactory_model::RiskId::new(id))
        .expect("reads")
        .expect("exists")
        .snapshot
        .status
        .as_str()
}

/// The ledger and an active initiative with no mission (INI-0005), which can be finished.
fn ledger_and_a_free_initiative() -> Fixture {
    let f = super::ledger_tests::ledger();
    f.initiative(
        "Free initiative",
        vec![minifactory_model::InitiativeEvent::Activated {
            initiative: minifactory_model::InitiativeId::new(5),
        }],
    );
    f
}

#[test]
fn each_new_act_moves_its_record_as_the_command_does() {
    use minifactory_model::InitiativeStatus as S;
    let f = ledger_and_a_free_initiative();
    let run = |act: Act| act.run(&f.store, Actor::Human).expect("runs").text();
    let id = |s: &str| s.to_owned();

    // Draft to active, with the drive the command creates, named in its output.
    assert_eq!(initiative_status(&f, 1), S::Draft);
    let text = run(Act::Activate { id: id("INI-0001") });
    assert_eq!(initiative_status(&f, 1), S::Active);
    let drive = f
        .store
        .initiative_drive(minifactory_model::InitiativeId::new(1))
        .expect("reads")
        .expect("a drive");
    assert!(
        text.lines()
            .any(|line| line == format!("drive {drive} INI-0001")),
        "{text}"
    );
    assert!(text.contains("initiative INI-0001 active"), "{text}");

    // Active to done, active to abandoned, and draft to abandoned.
    let text = run(Act::Finish { id: id("INI-0005") });
    assert_eq!(initiative_status(&f, 5), S::Done);
    assert!(text.contains("initiative INI-0005 done"), "{text}");
    let text = run(Act::AbandonInitiative { id: id("INI-0001") });
    assert_eq!(initiative_status(&f, 1), S::Abandoned);
    assert!(text.contains("initiative INI-0001 abandoned"), "{text}");
    f.initiative("Another draft", vec![]);
    run(Act::AbandonInitiative { id: id("INI-0006") });
    assert_eq!(initiative_status(&f, 6), S::Abandoned);

    // Raised to acknowledged, acknowledged to closed, open risk to accepted.
    assert_eq!(alert_status(&f, 1), "raised");
    let text = run(Act::Acknowledge { id: id("ALR-0001") });
    assert_eq!(alert_status(&f, 1), "acknowledged");
    assert!(text.contains("ALR-0001"), "{text}");
    assert_eq!(alert_status(&f, 3), "acknowledged");
    run(Act::Close { id: id("ALR-0003") });
    assert_eq!(alert_status(&f, 3), "closed");
    assert_eq!(risk_status(&f, 1), "open");
    let text = run(Act::AcceptRisk { id: id("RSK-0001") });
    assert_eq!(risk_status(&f, 1), "accepted");
    assert!(text.contains("RSK-0001"), "{text}");
}

#[test]
fn a_draft_a_ready_and_a_held_mission_are_abandoned_by_the_act() {
    let f = acting();
    for (mission, before) in [
        (5, MissionState::Draft),
        (8, MissionState::Ready),
        (3, MissionState::Held),
    ] {
        assert_eq!(state_of(&f, mission), before);
        let text = Act::AbandonMission {
            id: format!("MIS-{mission:04}"),
        }
        .run(&f.store, Actor::Human)
        .expect("runs")
        .text();
        assert_eq!(state_of(&f, mission), MissionState::Abandoned);
        assert!(
            text.starts_with(&format!("mission MIS-{mission:04} abandoned")),
            "{text}"
        );
    }
}

#[test]
fn each_new_act_is_refused_for_the_five_agent_roles_and_writes_nothing() {
    let id = |s: &str| s.to_owned();
    let acts = [
        (Act::Activate { id: id("INI-0001") }, "initiative activate"),
        (Act::Finish { id: id("INI-0005") }, "initiative done"),
        (
            Act::AbandonInitiative { id: id("INI-0001") },
            "initiative abandon",
        ),
        (Act::Acknowledge { id: id("ALR-0001") }, "note acknowledge"),
        (Act::AcceptRisk { id: id("RSK-0001") }, "note accept"),
        (Act::Close { id: id("ALR-0003") }, "note close"),
        (
            Act::AbandonMission { id: id("MIS-0005") },
            "mission abandon",
        ),
    ];
    for role in [
        Role::Author,
        Role::Coder,
        Role::Reviewer,
        Role::Fixer,
        Role::Steward,
    ] {
        let f = ledger_and_a_free_initiative();
        let before = refs(&f);
        for (act, command) in &acts {
            let Err(error) = act.run(&f.store, Actor::Agent(role)) else {
                panic!("{command} as {role} was not refused");
            };
            let line = Failure::from_error(&error).to_string();
            assert!(
                line.contains(&format!(
                    "{command} is a human gate, which an agent session with a role never passes"
                )),
                "{command} as {role}: {line}"
            );
            assert_eq!(refs(&f), before, "{command} as {role}");
        }
    }
}

// MIS-0119 milestone 2: the keys follow the record, wherever it is picked.

use super::app::Mode;
use super::pages::Layout;
use super::tests::keys_to;
use super::ticket_tests::{ids_of, opened, page_of};

/// The keys that open `page` from the start of the view.
fn keys(page: super::pages::Page) -> Vec<KeyEvent> {
    typed(&keys_to(page))
}

type Keys<'a> = &'a [(char, &'a str)];

fn downs(count: usize) -> Vec<KeyEvent> {
    std::iter::repeat_n(key(KeyCode::Down), count).collect()
}

fn app_after(f: &Fixture, keys: Vec<KeyEvent>) -> App {
    let mut app = App::new(read(&f.store, f.now).expect("reads")).with_look(Look::still());
    for event in keys {
        app.press(event);
    }
    app
}

/// Every place the record `id` of the page `digit` is picked from, each as an app with it
/// selected: Inbox and Home when it waits there, its page (the board and the list for
/// Missions), and its ticket.
fn places(f: &Fixture, digit: char, id: &str) -> Vec<(&'static str, App)> {
    let snapshot = read(&f.store, f.now).expect("reads");
    let mut apps = Vec::new();
    let row = inbox(&snapshot, f.now).iter().position(|row| row.id == id);
    if let Some(row) = row {
        apps.push(("Inbox", app_after(f, cat(vec![typed("2"), downs(row)]))));
        apps.push(("Home", app_after(f, downs(row))));
    }
    if digit == '7' {
        // No page lists a note since DEC-0076: Inbox and its ticket are where it is picked.
        apps.push(("ticket", opened(f, digit, id)));
        return apps;
    }
    let at = ids_of(&snapshot, f.now, digit)
        .iter()
        .position(|(row, _)| row == id)
        .unwrap_or_else(|| panic!("{id} is not on page {digit}"));
    if digit == '4' {
        apps.push(("Missions board", app_after(f, goto(f, Section::Queued, id))));
        let list = app_after(f, typed("7")).missions_layout_shown() == Layout::List;
        let toggle = if list { "" } else { "t" };
        apps.push((
            "Missions list",
            app_after(f, cat(vec![typed("7"), typed(toggle), downs(at)])),
        ));
    } else {
        apps.push((
            "its page",
            app_after(f, cat(vec![keys(page_of(digit)), downs(at)])),
        ));
    }
    apps.push(("ticket", opened(f, digit, id)));
    apps
}

/// The key line of `app` is `expected`, and each key of `avxudh` starts something exactly
/// when it is in it.
fn assert_bound(app: &mut App, expected: Keys<'_>, what: &str) {
    assert_eq!(app.keys(), expected, "{what}");
    for c in ACT_KEYS.chars() {
        app.mode = Mode::Browse;
        app.press(k(c));
        let started = app.mode != Mode::Browse;
        assert_eq!(
            started,
            expected.iter().any(|(key, _)| *key == c),
            "{what}: key {c}"
        );
    }
    app.mode = Mode::Browse;
}

const HOLD: (char, &str) = ('h', "hold");
const ABANDON: (char, &str) = ('x', "abandon");

/// `acting()`, a running mission no session works on (MIS-0009, an orphan of the Inbox)
/// and an abandoned one (MIS-0010).
fn every_state() -> Fixture {
    let f = acting();
    add_running(&f);
    let (gone, _) = f.mission("Gone", 1);
    f.declare(gone, vec![Declaration::Abandon]);
    f
}

/// A running mission that no session works on.
pub(super) fn add_running(f: &Fixture) -> MissionId {
    let (running, milestones) = f.mission("Going", 1);
    f.declare(
        running,
        vec![
            Declaration::Validate,
            Declaration::Milestone(minifactory_model::MilestoneEvent::Started {
                milestone: milestones[0],
            }),
        ],
    );
    running
}

/// The ledger, an active initiative with no mission (INI-0005) and a running mission
/// (MIS-0012).
fn every_state_and_the_ledger() -> Fixture {
    let f = ledger_and_a_free_initiative();
    add_running(&f);
    f
}

/// The keys that put the selection on the row `id` of the page `digit` (the board of
/// Missions for `4`).
fn page_to(f: &Fixture, digit: char, id: &str) -> Vec<KeyEvent> {
    if digit == '7' {
        // No page lists a note since DEC-0076: a raised alert is reached from the Inbox.
        return goto(f, Section::Waiting, id);
    }
    if digit == '4' {
        return goto(f, Section::Queued, id);
    }
    let snapshot = read(&f.store, f.now).expect("reads");
    let at = ids_of(&snapshot, f.now, digit)
        .iter()
        .position(|(row, _)| row == id)
        .unwrap_or_else(|| panic!("{id} is not on page {digit}"));
    cat(vec![keys(page_of(digit)), downs(at)])
}

/// Each new act: its name, the keys up to its confirmation, and the act, on a store made
/// by [`ledger_and_a_free_initiative`] (and by [`every_state_and_the_ledger`]).
fn new_act_cases(f: &Fixture) -> Vec<(&'static str, Vec<KeyEvent>, Act)> {
    let case = |name, digit, id: &str, c: char, act: Act| {
        (
            name,
            cat(vec![page_to(f, digit, id), typed(&c.to_string())]),
            act,
        )
    };
    let id = |text: &str| text.to_owned();
    vec![
        case(
            "activate",
            '3',
            "INI-0001",
            'v',
            Act::Activate { id: id("INI-0001") },
        ),
        case(
            "finish",
            '3',
            "INI-0005",
            'v',
            Act::Finish { id: id("INI-0005") },
        ),
        case(
            "abandon an initiative",
            '3',
            "INI-0001",
            'x',
            Act::AbandonInitiative { id: id("INI-0001") },
        ),
        case(
            "acknowledge",
            '7',
            "ALR-0001",
            'v',
            Act::Acknowledge { id: id("ALR-0001") },
        ),
        // An open risk and an acknowledged alert are on no page until Health is built
        // (DEC-0076): their keys are tested on their ticket only.
        case(
            "abandon a mission",
            '4',
            "MIS-0005",
            'x',
            Act::AbandonMission { id: id("MIS-0005") },
        ),
    ]
}

#[test]
fn a_missions_keys_follow_its_state_and_its_live_session_wherever_it_is_picked() {
    let f = every_state();
    assert_eq!(state_of(&f, 9), MissionState::Running);
    assert_eq!(state_of(&f, 10), MissionState::Abandoned);
    let table: [(&str, Keys<'_>); 10] = [
        // Ready with a live coder: held, never abandoned under its agent.
        ("MIS-0001", &[HOLD]),
        // In review, its reviewer stale: the session no longer stops an abandon.
        ("MIS-0002", &[HOLD, ABANDON]),
        ("MIS-0003", &[('u', "release"), ABANDON]),
        // Done and merged, abandoned: nothing.
        ("MIS-0004", &[]),
        ("MIS-0005", &[('v', "validate"), ABANDON]),
        ("MIS-0006", &[HOLD, ABANDON]),
        ("MIS-0007", &[('v', "done"), ('x', "abandoned")]),
        ("MIS-0008", &[HOLD, ABANDON]),
        ("MIS-0009", &[HOLD, ABANDON]),
        ("MIS-0010", &[]),
    ];
    let mut seen = Vec::new();
    for (id, expected) in table {
        for (place, mut app) in places(&f, '4', id) {
            // The oldest open question of MIS-0003 is answered first, on its ticket.
            let mut keys = expected.to_vec();
            if place == "ticket" && id == "MIS-0003" {
                keys.insert(0, ('a', "answer"));
            }
            assert_bound(&mut app, &keys, &format!("{id} from {place}"));
            seen.push(place);
        }
    }
    for place in ["Inbox", "Home", "Missions board", "Missions list", "ticket"] {
        assert!(seen.contains(&place), "{place} was not tried: {seen:?}");
    }
    // The orphan is a row of the Inbox, with the keys of its card.
    let rows: Vec<String> = inbox(&read(&f.store, f.now).expect("reads"), f.now)
        .into_iter()
        .map(|row| row.id)
        .collect();
    assert!(rows.contains(&"MIS-0009".to_owned()), "{rows:?}");
}

#[test]
fn a_done_mission_whose_merge_is_to_do_is_held_and_not_abandoned() {
    let f = seeded();
    f.unmerge(MissionId::new(4));
    assert_eq!(state_of(&f, 4), MissionState::Done);
    for (place, mut app) in places(&f, '4', "MIS-0004") {
        assert_bound(&mut app, &[HOLD], &format!("MIS-0004 from {place}"));
    }
}

#[test]
fn x_abandons_a_stale_mission_session_and_is_not_bound_under_a_live_one() {
    let f = acting();
    // MIS-0002's reviewer is stale and MIS-0001's coder is live.
    let abandon = |id: &str| play(&f, cat(vec![goto(&f, Section::Queued, id), typed("x")]));
    let screen = abandon("MIS-0002");
    assert!(
        screen.contains("minifactory mission abandon MIS-0002  [y] run"),
        "{screen}"
    );
    let screen = abandon("MIS-0001");
    assert!(!prompt_shown(&screen), "{screen}");
}

#[test]
fn h_holds_a_ready_a_running_and_a_review_mission_with_the_state_it_came_from() {
    for (id, before) in [
        (6, MissionState::Ready),
        (9, MissionState::Running),
        (2, MissionState::Review),
    ] {
        let f = every_state();
        assert_eq!(state_of(&f, id), before);
        let name = format!("MIS-{id:04}");
        let keys = cat(vec![
            goto(&f, Section::Queued, &name),
            typed("h"),
            typed("no budget"),
            vec![key(ENTER)],
        ]);
        let screen = play(&f, keys.clone());
        assert!(
            screen.contains(&format!(
                "minifactory mission hold {name} \"no budget\" --next \"minifactory mission release {name}\"  [y] run"
            )),
            "{name}:\n{screen}"
        );
        play(&f, with_y(keys));
        let held = f
            .store
            .read::<MissionSnapshot>(MissionId::new(id))
            .expect("reads")
            .expect("exists")
            .snapshot;
        assert_eq!(held.state, MissionState::Held, "{name}");
        let hold = held.held.expect("held");
        assert_eq!(hold.from, before, "{name}");
        assert_eq!(hold.reason, "no budget");
        assert_eq!(hold.next, format!("minifactory mission release {name}"));
    }
}

#[test]
fn an_initiatives_keys_follow_its_status_wherever_it_is_picked() {
    let f = super::ledger_tests::ledger();
    let table: [(&str, Keys<'_>); 4] = [
        ("INI-0001", &[('v', "activate"), ABANDON]),
        ("INI-0002", &[('v', "done"), ABANDON]),
        ("INI-0003", &[]),
        ("INI-0004", &[]),
    ];
    let mut seen = Vec::new();
    for (id, expected) in table {
        for (place, mut app) in places(&f, '3', id) {
            assert_bound(&mut app, expected, &format!("{id} from {place}"));
            seen.push(place);
        }
    }
    for place in ["Inbox", "Home", "ticket"] {
        assert!(seen.contains(&place), "{place} was not tried: {seen:?}");
    }
}

#[test]
fn a_notes_keys_follow_its_type_and_status_wherever_it_is_picked() {
    let f = super::ledger_tests::ledger();
    let snapshot = read(&f.store, f.now).expect("reads");
    let status = |id: &str| {
        snapshot
            .ledger
            .notes
            .iter()
            .find(|note| note.id == id)
            .unwrap_or_else(|| panic!("{id}"))
            .status
    };
    for (id, expected) in [
        ("ALR-0001", "raised"),
        ("ALR-0002", "closed"),
        ("ALR-0003", "acknowledged"),
        ("RSK-0001", "open"),
        ("RSK-0002", "accepted"),
    ] {
        assert_eq!(status(id), expected, "{id}");
    }
    let acknowledge: Keys<'_> = &[('v', "acknowledge")];
    let close: Keys<'_> = &[('x', "close")];
    let accept: Keys<'_> = &[('v', "accept")];
    let mut seen = Vec::new();
    for note in &snapshot.ledger.notes {
        let expected: Keys<'_> = match note.id.as_str() {
            "ALR-0001" => acknowledge,
            "ALR-0003" => close,
            "RSK-0001" => accept,
            // A closed alert, an accepted risk, and every other type.
            _ => &[],
        };
        for (place, mut app) in places(&f, '7', &note.id) {
            assert_bound(&mut app, expected, &format!("{} from {place}", note.id));
            seen.push(place);
        }
    }
    for place in ["Inbox", "Home", "ticket"] {
        assert!(seen.contains(&place), "{place} was not tried: {seen:?}");
    }
    // `x` on a raised alert starts nothing, and `v` on an acknowledged one neither.
    for (id, key) in [("ALR-0001", 'x'), ("ALR-0003", 'v')] {
        let mut app = places(&f, '7', id).remove(0).1;
        app.press(k(key));
        assert_eq!(app.mode, Mode::Browse, "{key} on {id}");
    }
}

#[test]
fn on_initiatives_v_finishes_an_active_initiative_and_d_always_deletes_a_view() {
    let f = super::ledger_tests::ledger();
    let snapshot = read(&f.store, f.now).expect("reads");
    let at = |id: &str| {
        ids_of(&snapshot, f.now, '3')
            .iter()
            .position(|(row, _)| row == id)
            .expect(id)
    };
    let screen_of_app = |app: &App| screen_of(&super::shell_tests::render(app, 200, 40, true));

    // DEC-0082: `d` is the deletion of a view on every row, never an act.
    let mut active = app_after(&f, cat(vec![typed("3"), downs(at("INI-0002"))]));
    assert!(screen_of_app(&active).contains("v done"));
    assert!(screen_of_app(&active).contains("d delete"));
    active.press(k('v'));
    assert_eq!(
        active.mode,
        Mode::Confirm(Act::Finish {
            id: "INI-0002".to_owned()
        })
    );
    let screen = play(&f, cat(vec![typed("3"), downs(at("INI-0002")), typed("v")]));
    assert!(
        screen.contains("minifactory initiative done INI-0002  [y] run, any other key cancels"),
        "{screen}"
    );

    // On the active one as on the draft one, `d` asks to delete a view (DEC-0061).
    active.mode = Mode::Browse;
    active.press(k('d'));
    assert!(!matches!(active.mode, Mode::Confirm(_)));
    let mut draft = app_after(&f, cat(vec![typed("3"), downs(at("INI-0001"))]));
    assert!(screen_of_app(&draft).contains("d delete"));
    draft.press(k('d'));
    assert_eq!(draft.mode, Mode::Browse);
    assert!(draft.result.is_some(), "the deletion of a view was asked");
}

#[test]
fn read_only_and_a_project_opened_from_the_selector_bind_none_of_the_new_keys() {
    use super::selector::Choice;
    let f = super::ledger_tests::ledger();
    let before = refs(&f);
    let snapshot = read(&f.store, f.now).expect("reads");
    let ids = |digit| -> Vec<String> {
        ids_of(&snapshot, f.now, digit)
            .into_iter()
            .map(|(id, _)| id)
            .collect()
    };
    let other = Choice {
        name: "other".to_owned(),
        path: f.path().to_path_buf(),
        home: false,
        error: None,
    };
    let mut tried = 0;
    for (digit, rows) in [('4', ids('4')), ('3', ids('3'))] {
        for id in rows {
            for from_selector in [false, true] {
                // The page, then the ticket of the row.
                for ticket in [false, true] {
                    let mut app =
                        App::new(read(&f.store, f.now).expect("reads")).with_look(Look::still());
                    if from_selector {
                        app.switched(read(&f.store, f.now).expect("reads"), &other);
                    } else {
                        app = app.read_only();
                    }
                    let at = ids_of(&snapshot, f.now, digit)
                        .iter()
                        .position(|(row, _)| *row == id)
                        .expect("row");
                    for event in cat(vec![keys(page_of(digit)), downs(at)]) {
                        app.press(event);
                    }
                    if ticket {
                        f.here(|| app.press(key(ENTER)));
                        assert_eq!(app.tickets.len(), 1, "{id}");
                    }
                    assert!(app.keys().is_empty(), "{id}: the key line binds none");
                    for c in "vdxh".chars() {
                        assert_eq!(app.press(k(c)), Flow::Continue, "{id} {c}");
                        assert_eq!(app.mode, Mode::Browse, "{id} {c}");
                    }
                    assert_eq!(app.press(k('y')), Flow::Continue, "{id} y");
                    tried += 1;
                }
            }
        }
    }
    assert!(tried > 60, "{tried}");
    // The same through the loop, from the Inbox: nothing carried out.
    let waiting = inbox(&snapshot, f.now);
    for row in &waiting {
        for c in "vdxh".chars() {
            let keys = with_y(cat(vec![
                goto(&f, Section::Waiting, &row.id),
                typed(&c.to_string()),
            ]));
            let screen = play_as(&f, Actor::Human, true, keys);
            assert!(!prompt_shown(&screen), "{} {c}:\n{screen}", row.id);
        }
    }
    assert_eq!(refs(&f), before, "read-only writes nothing");
}

// MIS-0119 milestone 3: from the key to the record, through the loop.

#[test]
fn each_new_act_asks_first_and_any_key_but_y_cancels_it() {
    let f = ledger_and_a_free_initiative();
    let before = refs(&f);
    for (name, keys, act) in new_act_cases(&f) {
        let screen = play(&f, keys.clone());
        let last = screen
            .lines()
            .rev()
            .find(|line| !line.trim().is_empty())
            .unwrap_or_default();
        assert!(
            last.contains(&format!(
                "{}  [y] run, any other key cancels",
                act.command()
            )),
            "{name} asks on the last row:\n{screen}"
        );
        assert_eq!(refs(&f), before, "{name}: nothing is written before `y`");
        for cancel in [key(ESC), k('n'), key(ENTER), k(' ')] {
            let mut played = keys.clone();
            played.push(cancel);
            let screen = play(&f, played);
            assert!(!screen.contains("[y] run"), "{name} {cancel:?}:\n{screen}");
            assert_eq!(refs(&f), before, "{name} {cancel:?}");
        }
    }
}

/// The lines the command's own function prints for `act`, on a store like `f`'s.
fn expected_lines(make: fn() -> Fixture, name: &str) -> Vec<String> {
    let f = make();
    let (_, _, act) = new_act_cases(&f)
        .into_iter()
        .find(|(case, _, _)| *case == name)
        .expect(name);
    super::act::result_lines(&act.run(&f.store, Actor::Human))
}

fn plain() -> Fixture {
    ledger_and_a_free_initiative()
}

fn sent() -> Fixture {
    authority_on(ledger_and_a_free_initiative())
}

#[test]
fn y_carries_each_new_act_out_and_the_panel_holds_every_line_of_its_output() {
    use minifactory_model::InitiativeStatus as S;
    for make in [plain as fn() -> Fixture, sent] {
        let with_authority = make().store.authority().is_some();
        for (name, keys, act) in new_act_cases(&make()) {
            let f = make();
            let screen = play(&f, with_y(keys));
            // The record is in the status the command gives it.
            match name {
                "activate" => assert_eq!(initiative_status(&f, 1), S::Active, "{screen}"),
                "finish" => assert_eq!(initiative_status(&f, 5), S::Done, "{screen}"),
                "abandon an initiative" => {
                    assert_eq!(initiative_status(&f, 1), S::Abandoned, "{screen}");
                }
                "acknowledge" => assert_eq!(alert_status(&f, 1), "acknowledged", "{screen}"),
                "accept a risk" => assert_eq!(risk_status(&f, 1), "accepted", "{screen}"),
                "close" => assert_eq!(alert_status(&f, 3), "closed", "{screen}"),
                "abandon a mission" => {
                    assert_eq!(state_of(&f, 5), MissionState::Abandoned, "{screen}");
                }
                other => panic!("{other}"),
            }
            let rows = panel_of(&screen, &act.command())
                .unwrap_or_else(|| panic!("{name}: no panel\n{screen}"));
            let expected = expected_lines(make, name);
            assert_eq!(rows, expected, "{name}\n{screen}");
            if name == "activate" {
                assert!(
                    rows.iter()
                        .any(|row| row.starts_with("drive DRV-") && row.ends_with(" INI-0001")),
                    "{rows:?}"
                );
            }
            if with_authority {
                let tail = &rows[rows.len() - 2..];
                assert_eq!(tail, ["unsent origin", "next minifactory sync"], "{name}");
            } else {
                assert!(
                    !rows.iter().any(|row| row.starts_with("unsent ")),
                    "{name}: {rows:?}"
                );
            }
        }
    }
}

/// Plays `keys`, then `between` on the store, then `y`: the record moved after the
/// confirmation. Returns the screen, and the refs as `between` left them.
fn play_with_move(
    f: &Fixture,
    keys: Vec<KeyEvent>,
    between: impl Fn(&Fixture),
) -> (String, String) {
    let left = std::cell::RefCell::new(String::new());
    let mut steps: VecDeque<Step<'_>> = keys.into_iter().map(Step::Key).collect();
    steps.push_back(Step::Do(Box::new(|| {
        between(f);
        *left.borrow_mut() = refs(f);
    })));
    steps.push_back(Step::Key(k('y')));
    let mut terminal = Terminal::new(TestBackend::new(200, 40)).expect("terminal");
    let mut world = Seen {
        f,
        actor: Actor::Human,
        raised: Raised::NONE,
        after_carry: Raised::NONE,
    };
    event_loop(&mut terminal, &mut Steps(steps), &mut world, false).expect("quits");
    (screen_of(&terminal), left.into_inner())
}

#[test]
fn a_record_that_moved_before_y_shows_the_commands_own_error_and_nothing_more_is_written() {
    type Move = fn(&Fixture);
    let cases: [(&str, Move); 7] = [
        ("activate", |f| {
            f.here(|| crate::initiative::activate("INI-0001"))
                .expect("moved");
        }),
        ("finish", |f| {
            f.here(|| crate::initiative::done("INI-0005"))
                .expect("moved");
        }),
        ("abandon an initiative", |f| {
            f.here(|| crate::initiative::abandon("INI-0001"))
                .expect("moved");
        }),
        ("acknowledge", |f| {
            f.here(|| crate::note::acknowledge("ALR-0001"))
                .expect("moved");
        }),
        ("abandon a mission", |f| {
            f.here(|| crate::mission::abandon("MIS-0005"))
                .expect("moved");
        }),
        // A live session of the mission starts in between.
        ("abandon a mission", |f| {
            f.session(
                MissionId::new(5),
                Role::Coder,
                "laptop",
                f.now.as_unix_seconds() - 30,
                &[],
            );
        }),
        // Nothing moves: INI-0002 has missions under way, which the command refuses.
        ("finish", |_| {}),
    ];
    for (at, (name, between)) in cases.into_iter().enumerate() {
        // The last case finishes INI-0002, whose missions are under way: it is its own act.
        let finishes_busy = at == 6;
        let f = plain();
        let (keys, act) = if finishes_busy {
            (
                cat(vec![page_to(&f, '3', "INI-0002"), typed("v")]),
                Act::Finish {
                    id: "INI-0002".to_owned(),
                },
            )
        } else {
            let (_, keys, act) = new_act_cases(&f)
                .into_iter()
                .find(|(case, _, _)| *case == name)
                .expect(name);
            (keys, act)
        };
        // The error the command gives on a store moved the same way.
        let twin = plain();
        between(&twin);
        let Err(error) = act.run(&twin.store, Actor::Human) else {
            panic!("{name} #{at}: the command accepted it");
        };
        let line = Failure::from_error(&error).to_string();
        assert_eq!(line.lines().count(), 1, "{line}");

        let (screen, moved) = play_with_move(&f, keys, between);
        let rows = panel_of(&screen, &act.command())
            .unwrap_or_else(|| panic!("{name} #{at}: no panel\n{screen}"));
        assert_eq!(rows.join(" "), line, "{name} #{at}\n{screen}");
        assert_eq!(
            refs(&f),
            moved,
            "{name} #{at}: the view wrote after the move"
        );
        if at == 5 {
            assert!(
                line.contains("SES-") && line.contains("minifactory logs MIS-0005"),
                "{line}"
            );
        }
        if finishes_busy {
            assert!(line.contains("a mission of it is under way"), "{line}");
        }
    }
}
