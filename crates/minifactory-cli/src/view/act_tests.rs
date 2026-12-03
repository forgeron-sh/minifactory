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
            let mut keys = typed("4");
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
        ("done", cat(vec![waiting("MIS-0007"), typed("d")])),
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

/// What the table of DEC-0028 binds: the keys of an item, by the section it is shown in
/// and what it is.
pub(super) fn bound(section: Section, id: &str) -> &'static str {
    match (section, id) {
        (Section::Waiting, "QST-0001") => "a",
        (Section::Waiting, "MIS-0005") => "v",
        (Section::Waiting, "DEC-0001") => "vx",
        (Section::Waiting, "MIS-0003") => "u",
        (Section::Waiting, "MIS-0007") => "dx",
        (Section::Queued, _) => "h",
        _ => "",
    }
}

pub(super) const ACT_KEYS: &str = "avxudh";

pub(super) fn prompt_shown(screen: &str) -> bool {
    screen.contains("(Enter submits, Esc cancels)") || screen.contains("[y] run")
}

/// What the table of DEC-0028 binds to a mission on the board of Missions, by what it is.
fn bound_mission(state: MissionState, queued: bool) -> &'static str {
    match (state, queued) {
        (MissionState::Draft, _) => "v",
        (MissionState::Held, _) => "u",
        (MissionState::Problem, _) => "dx",
        (_, true) => "h",
        _ => "",
    }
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
            let expected = bound(Section::Waiting, &item.id).contains(c);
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
        let queued = snapshot
            .queued
            .iter()
            .any(|mission| mission.mission.id.to_string() == card.id);
        for c in ACT_KEYS.chars() {
            let keys = cat(vec![
                goto(&f, Section::Queued, &card.id),
                typed(&c.to_string()),
            ]);
            let screen = play(&f, keys);
            let expected = bound_mission(card.state, queued).contains(c);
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
    for role in [Role::Coder, Role::Author, Role::Reviewer, Role::Fixer] {
        let f = acting();
        let before = refs(&f);
        for (name, keys) in act_keys(&f) {
            let screen = play_as(&f, Actor::Agent(role), false, with_y(keys));
            assert!(
                screen.contains("is a human gate, which an agent session with a role never passes"),
                "{name} as {role}:\n{screen}"
            );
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
    assert_eq!(waiting_count(&play(&f, Vec::new())), "Inbox 2");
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
    // The count is of missions: the question was on the held mission, which still waits, so
    // the row is what shows that the question is gone.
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

/// MIS-0078 milestone 4: a raised alert is in the waiting section, and no key is bound
/// for it: acknowledging stays `minifactory note acknowledge`.
#[test]
fn a_raised_alert_is_listed_in_waiting_and_the_act_keys_offer_nothing_for_it() {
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
    assert!(app.keys().is_empty(), "{:?}", app.keys());
    // The keys of the other acts do nothing on it, in the list and in its detail.
    for _ in 0..2 {
        for c in ['v', 'x', 'a', 'h', 'u', 'd'] {
            assert!(matches!(app.press(k(c)), Flow::Continue), "{c}");
            assert!(app.keys().is_empty(), "{c}: {:?}", app.keys());
        }
        app.press(key(ENTER));
    }
    // Nothing was carried out: the alert is raised still.
    let kept = f
        .store
        .read::<Alert>(id)
        .expect("reads")
        .expect("exists")
        .snapshot;
    assert_eq!(kept.status.as_str(), "raised");
}

/// MIS-0083 milestone 4: a draft initiative is a row of Needs you with no key bound for
/// it, since an act on it is a later change: `v` runs nothing, as it would run `mission
/// ready` on a draft mission.
#[test]
fn a_draft_initiative_offers_no_key_and_v_runs_nothing_while_a_draft_mission_keeps_v() {
    let f = seeded();
    f.initiative("Typed notes", vec![]);
    let before = refs(&f);
    let snapshot = read(&f.store, f.now).expect("reads");
    let mut app = App::new(snapshot).with_look(Look::still());
    for event in goto(&f, Section::Waiting, "INI-0001") {
        app.press(event);
    }
    assert!(app.keys().is_empty(), "{:?}", app.keys());
    for _ in 0..2 {
        for c in ['v', 'x', 'a', 'h', 'u', 'd', 'y'] {
            assert!(matches!(app.press(k(c)), Flow::Continue), "{c}");
            assert!(app.keys().is_empty(), "{c}: {:?}", app.keys());
        }
        app.press(key(ENTER));
    }

    // Through the loop: `v` and then `y` carry nothing out.
    let screen = play(
        &f,
        with_y(cat(vec![
            goto(&f, Section::Waiting, "INI-0001"),
            typed("v"),
        ])),
    );
    assert!(!screen.contains("mission MIS-0005 ready"), "{screen}");
    assert_eq!(refs(&f), before, "the store changed");
    assert_eq!(state_of(&f, 5), MissionState::Draft);

    // A draft mission selected the same way still offers `v`.
    let mut app = App::new(read(&f.store, f.now).expect("reads")).with_look(Look::still());
    for event in goto(&f, Section::Waiting, "MIS-0005") {
        app.press(event);
    }
    let keys = app.keys();
    assert!(keys.iter().any(|(c, _)| *c == 'v'), "{keys:?}");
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
    let mut f = acting();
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
    // `4` goes to Missions: the panel is gone and the page changed.
    let f = with_authority();
    let mut keys = accepting(&f);
    keys.extend(typed("4"));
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

/// MIS-0119 milestone 1: the seven acts of DEC-0068, as values.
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
