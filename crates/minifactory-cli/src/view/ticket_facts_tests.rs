//! MIS-0121: what the tickets show of what the model holds, on ratatui's test backend.

use crossterm::event::{KeyCode, KeyEvent};
use minifactory_model::{
    Declaration, Finding, FixEvent, FixId, HumanForm, Mission, MissionEvent, MissionId,
    MissionState, Resolution, Role, Timestamp, Verdict,
};
use minifactory_store::Record;

use super::act_tests::acting;
use super::ledger_tests::ledger;
use super::screen_tests::{key, screen_of};
use super::shell_tests::{press_all, render};
use super::tests::Fixture;
use super::ticket::{Mood, sentence};
use super::ticket_tests::opened;

fn tabs(count: usize) -> Vec<KeyEvent> {
    vec![key(KeyCode::Tab); count]
}

fn shown(app: &super::app::App, width: u16, height: u16) -> String {
    screen_of(&render(app, width, height, false))
}

// Milestone 1: the mission ticket.

fn mission_id(text: &str) -> MissionId {
    text.parse().expect("a mission id")
}

fn event(event: MissionEvent) -> Record<Mission, MissionEvent> {
    Record::Event(event)
}

fn said(record: &Record<Mission, MissionEvent>, actor: Option<Role>) -> (String, Mood) {
    let found = sentence(record, actor);
    (found.text, found.mood)
}

#[test]
fn the_sentence_of_each_event_of_a_mission_log_is_the_one_of_the_table() {
    let mission = mission_id("MIS-0001");
    let fix: FixId = "FIX-0004".parse().expect("id");
    let reviewer = Some(Role::Reviewer);
    let human = Some(Role::Human(HumanForm::Terminal));
    let finding = |title: &str| Finding {
        title: title.to_owned(),
        body: String::new(),
    };
    let verdict = |verdict, fixes: Vec<FixId>, findings: Vec<Finding>| {
        event(MissionEvent::Verdict {
            mission,
            verdict,
            fixes,
            findings,
        })
    };
    type Case = (
        Record<Mission, MissionEvent>,
        Option<Role>,
        &'static str,
        Mood,
    );
    let cases: Vec<Case> = vec![
        (
            Record::Created(Mission::new(mission, "A mission")),
            human,
            "human created the mission",
            Mood::Plain,
        ),
        (
            event(MissionEvent::Validated { mission }),
            human,
            "human validated it",
            Mood::Plain,
        ),
        (
            event(MissionEvent::Started { mission }),
            Some(Role::Coder),
            "coder started the first milestone",
            Mood::Plain,
        ),
        (
            event(MissionEvent::ReviewRequested { mission }),
            Some(Role::Coder),
            "coder asked for a review",
            Mood::Plain,
        ),
        (
            verdict(Verdict::Valid, Vec::new(), Vec::new()),
            reviewer,
            "reviewer: valid",
            Mood::Good,
        ),
        (
            verdict(Verdict::NotValid, vec![fix], Vec::new()),
            reviewer,
            "reviewer: not valid, a fix round of 1 item",
            Mood::Bad,
        ),
        (
            verdict(Verdict::NotValid, vec![fix, fix], Vec::new()),
            reviewer,
            "reviewer: not valid, a fix round of 2 items",
            Mood::Bad,
        ),
        // A verdict that lists both, as the fixtures of the acts write it: the round wins.
        (
            verdict(Verdict::NotValid, vec![fix], vec![finding("one")]),
            reviewer,
            "reviewer: not valid, a fix round of 1 item",
            Mood::Bad,
        ),
        (
            verdict(Verdict::NotValid, Vec::new(), vec![finding("one")]),
            reviewer,
            "reviewer: not valid after the last round, 1 finding",
            Mood::Bad,
        ),
        (
            verdict(
                Verdict::NotValid,
                Vec::new(),
                vec![finding("one"), finding("two")],
            ),
            reviewer,
            "reviewer: not valid after the last round, 2 findings",
            Mood::Bad,
        ),
        (
            verdict(Verdict::NotValid, Vec::new(), Vec::new()),
            reviewer,
            "reviewer: not valid",
            Mood::Bad,
        ),
        (
            event(MissionEvent::Resolved {
                mission,
                resolution: Resolution::Done,
            }),
            human,
            "human resolved it: done",
            Mood::Good,
        ),
        (
            event(MissionEvent::Resolved {
                mission,
                resolution: Resolution::Abandoned,
            }),
            human,
            "human resolved it: abandoned",
            Mood::Plain,
        ),
        (
            event(MissionEvent::Held {
                mission,
                reason: "reviewer stopped".to_owned(),
                next: "minifactory show MIS-0001".to_owned(),
            }),
            Some(Role::Steward),
            "steward held it: reviewer stopped · next minifactory show MIS-0001",
            Mood::Held,
        ),
        (
            event(MissionEvent::Released { mission }),
            human,
            "human released it",
            Mood::Plain,
        ),
        (
            event(MissionEvent::Abandoned { mission }),
            None,
            "unknown abandoned it",
            Mood::Plain,
        ),
        (
            event(MissionEvent::Conflicted {
                mission,
                base: "abc".to_owned(),
                paths: vec!["a.rs".to_owned(), "b/c.rs".to_owned()],
                fix,
            }),
            None,
            "merge conflicted in a.rs, b/c.rs: merge round opened with FIX-0004",
            Mood::Bad,
        ),
        (
            event(MissionEvent::Conflicted {
                mission,
                base: "abc".to_owned(),
                paths: Vec::new(),
                fix,
            }),
            None,
            "merge conflicted: merge round opened with FIX-0004",
            Mood::Bad,
        ),
    ];
    for (record, actor, text, mood) in cases {
        assert_eq!(said(&record, actor), (text.to_owned(), mood), "{text}");
    }
}

/// The text of the rows of the card titled `title` on `screen`, between its walls.
fn card_rows(screen: &str, title: &str) -> Vec<String> {
    let lines: Vec<Vec<char>> = screen.lines().map(|line| line.chars().collect()).collect();
    let needle: Vec<char> = format!(" {title} ").chars().collect();
    let Some((at, x)) = lines.iter().enumerate().find_map(|(at, line)| {
        line.windows(needle.len())
            .position(|window| window == needle.as_slice())
            .map(|x| (at, x.saturating_sub(1)))
    }) else {
        return Vec::new();
    };
    let mut rows = Vec::new();
    for line in &lines[at + 1..] {
        if line.get(x) != Some(&'│') {
            break;
        }
        let inside: String = line.iter().skip(x + 1).take_while(|c| **c != '│').collect();
        rows.push(inside.trim().to_owned());
    }
    rows
}

#[test]
fn a_mission_ticket_lists_its_touches_and_its_decided_decisions_in_two_cards() {
    let f = ledger();
    f.mission_scoped(
        "Scoped",
        &["crates/a/**", "docs/b.md"],
        &["DEC-0002", "DEC-0099"],
    );
    let app = opened(&f, '4', "Scoped");
    let screen = shown(&app, 170, 40);
    let touches = card_rows(&screen, "Touches");
    assert_eq!(touches.len(), 2, "{screen}");
    assert!(touches[0].ends_with("crates/a/**"), "{touches:?}");
    assert!(touches[1].ends_with("docs/b.md"), "{touches:?}");
    let decided = card_rows(&screen, "Decided");
    assert_eq!(decided.len(), 2, "{screen}");
    assert!(
        decided[0].ends_with("DEC-0002  Accepted one"),
        "the title comes from the ledger: {decided:?}"
    );
    // The ledger lacks DEC-0099: its identifier stands alone.
    assert!(decided[1].ends_with("DEC-0099"), "{decided:?}");
    assert!(!decided[1].contains("DEC-0099  "), "{decided:?}");
    // The cards sit under the properties, not above them.
    let row_of = |word: &str| {
        screen
            .lines()
            .position(|line| line.contains(word))
            .unwrap_or_else(|| panic!("{word}:\n{screen}"))
    };
    assert!(
        row_of(" Properties ") < row_of(" Touches ") && row_of(" Touches ") < row_of(" Decided "),
        "{screen}"
    );
}

#[test]
fn a_mission_with_no_touches_and_no_decision_says_none_in_each_card() {
    let f = ledger();
    let app = opened(&f, '4', "MIS-0005");
    let screen = shown(&app, 170, 40);
    assert_eq!(card_rows(&screen, "Touches"), ["none"], "{screen}");
    assert_eq!(card_rows(&screen, "Decided"), ["none"], "{screen}");
}

#[test]
fn a_card_that_does_not_fit_ends_with_the_count_left_and_one_with_no_room_is_not_drawn() {
    let f = ledger();
    let globs: Vec<String> = (1..=12).map(|n| format!("src/part{n:02}/**")).collect();
    let refs: Vec<&str> = globs.iter().map(String::as_str).collect();
    f.mission_scoped("Wide", &refs, &["DEC-0002"]);
    let app = opened(&f, '4', "Wide");
    // 170x32: the properties card, with its next command, and the top margin of DEC-0081
    // leave room for a card of six rows.
    let screen = shown(&app, 170, 32);
    let touches = card_rows(&screen, "Touches");
    assert_eq!(touches.len(), 6, "{screen}");
    assert!(touches[4].ends_with("src/part05/**"), "{touches:?}");
    assert_eq!(touches[5], "+7 more", "{touches:?}");
    assert!(!screen.contains("src/part06/**"), "{screen}");
    // Nothing is left for the second card, which is not drawn at all.
    assert!(!screen.contains(" Decided "), "{screen}");
    // 170x24 leaves the first card under 3 rows of room.
    let screen = screen_of(&render(&app, 170, 24, false));
    assert!(!screen.contains(" Touches "), "{screen}");
}

#[test]
fn a_held_mission_shows_why_after_its_state_and_a_running_one_shows_no_hold() {
    let f = ledger();
    let app = opened(&f, '4', "MIS-0003");
    let screen = shown(&app, 170, 40);
    let rows: Vec<&str> = screen.lines().collect();
    let at = |word: &str| {
        rows.iter()
            .position(|row| row.contains(word))
            .unwrap_or_else(|| panic!("{word}:\n{screen}"))
    };
    // The state row is the first of the properties; the reason follows it at once.
    assert_eq!(at("held: reviewer stopped"), at("  held") + 1, "{screen}");
    // The hold's next command is still the last row of the card (MIS-0118).
    assert!(
        screen.contains("next minifactory show MIS-0003"),
        "{screen}"
    );
    let app = opened(&f, '4', "MIS-0001");
    let screen = shown(&app, 170, 40);
    assert!(!screen.contains("held:"), "{screen}");
}

/// A mission that went through every round of fix and whose last verdict kept `findings`.
fn blocked(f: &Fixture, findings: &[(&str, &str)]) -> MissionId {
    let (id, milestones) = f.mission("Blocked one", 1);
    f.to_review(id, &milestones);
    for round in 1..=minifactory_model::MAX_FIX_ROUNDS {
        let item = f
            .store
            .allocate::<FixId>(crate::drive::role_of(crate::actor::Actor::Human))
            .expect("id");
        f.declare(
            id,
            vec![
                Declaration::NotValid {
                    fixes: vec![item],
                    findings: vec![Finding {
                        title: format!("round {round}"),
                        body: String::new(),
                    }],
                },
                Declaration::Fix(FixEvent::Started { item }),
                Declaration::Fix(FixEvent::Done {
                    item,
                    at: Timestamp::from_unix_seconds(20),
                }),
            ],
        );
    }
    f.declare(
        id,
        vec![Declaration::NotValid {
            fixes: Vec::new(),
            findings: findings
                .iter()
                .map(|(title, body)| Finding {
                    title: (*title).to_owned(),
                    body: (*body).to_owned(),
                })
                .collect(),
        }],
    );
    id
}

#[test]
fn a_mission_in_problem_shows_its_last_verdict_and_its_findings_first_in_the_overview() {
    let f = ledger();
    let id = blocked(
        &f,
        &[
            (
                "The grammar is wrong",
                "Line one of the first body.\nLine two.",
            ),
            ("The tests are loose", "The second body."),
        ],
    );
    let app = opened(&f, '4', &id.to_string());
    assert_eq!(app.tickets.last().expect("a ticket").tab_name(), "Overview");
    let screen = shown(&app, 170, 40);
    let rows: Vec<&str> = screen.lines().collect();
    let at = |word: &str| {
        rows.iter()
            .position(|row| row.contains(word))
            .unwrap_or_else(|| panic!("{word}:\n{screen}"))
    };
    // The verdict follows the state row, in the properties.
    // The row wraps in the card: its second line is the word that did not fit.
    assert_eq!(at("verdict not valid · 2"), at("  problem") + 1, "{screen}");
    assert!(
        rows[at("verdict not valid · 2") + 1].contains("findings"),
        "{screen}"
    );
    // Blocking starts the Overview, before the body of the mission and its milestones.
    assert!(at("Blocking") < at("Done when"), "{screen}");
    let blocking = at("Blocking");
    assert!(
        rows[blocking + 1].contains("1. The grammar is wrong"),
        "{screen}"
    );
    assert!(
        rows[blocking + 2].contains("  Line one of the first body."),
        "{screen}"
    );
    assert!(rows[blocking + 3].contains("  Line two."), "{screen}");
    assert!(at("2. The tests are loose") > blocking + 3, "{screen}");
    assert!(screen.contains("The second body."), "{screen}");
}

#[test]
fn one_finding_is_said_in_the_singular_and_none_says_the_last_verdict_kept_none() {
    let f = ledger();
    let id = blocked(&f, &[("Only one", "Why.")]);
    let app = opened(&f, '4', &id.to_string());
    let one = shown(&app, 170, 40);
    assert!(one.contains("verdict not valid · 1 finding"), "{one}");
    assert!(!one.contains("1 findings"), "{one}");
    // `acting()`'s MIS-0007 went through the same rounds and its last verdict kept none.
    let f = acting();
    let app = opened(&f, '4', "MIS-0007");
    let none = shown(&app, 170, 40);
    assert!(none.contains("verdict not valid · 0"), "{none}");
    let rows: Vec<&str> = none.lines().collect();
    let heading = rows
        .iter()
        .position(|row| row.contains("Blocking"))
        .unwrap_or_else(|| panic!("Blocking:\n{none}"));
    assert!(
        rows[heading + 1].contains("The last verdict kept no findings."),
        "{none}"
    );
    // A mission that is not in problem has neither.
    let app = opened(&f, '4', "MIS-0001");
    let running = shown(&app, 170, 40);
    assert!(
        !running.contains("Blocking") && !running.contains("verdict"),
        "{running}"
    );
    assert_eq!(MissionState::Problem.as_str(), "problem");
}

#[test]
fn the_activity_of_a_mission_is_in_sentences_newest_first_with_the_time_and_the_commit() {
    let f = acting();
    let output = f
        .here(|| crate::read::log(Some("MIS-0007")))
        .expect("the log");
    // event <id> <name> <time> <head> <actor>, oldest first.
    let events: Vec<Vec<String>> = output
        .lines()
        .iter()
        .filter(|line| line.starts_with("event "))
        .map(|line| line.split(' ').map(str::to_owned).collect())
        .collect();
    let sentences = [
        "human: not valid",
        "human asked for a review",
        "human: not valid, a fix round of 1 item",
        "human asked for a review",
        "human: not valid, a fix round of 1 item",
        "human asked for a review",
        "human: not valid, a fix round of 1 item",
        "human asked for a review",
        "human started the first milestone",
        "human validated it",
        "human created the mission",
    ];
    assert_eq!(events.len(), sentences.len(), "{events:?}");
    let mut app = opened(&f, '4', "MIS-0007");
    press_all(&mut app, tabs(1));
    assert_eq!(app.tickets.last().expect("a ticket").tab_name(), "Activity");
    let screen = shown(&app, 170, 50);
    let rows: Vec<&str> = screen.lines().collect();
    let mut after = 0;
    for (event, sentence) in events.iter().rev().zip(sentences) {
        let [_, _, _, time, head, _] = event.as_slice() else {
            panic!("{event:?}");
        };
        let found = rows
            .iter()
            .enumerate()
            .skip(after)
            .find(|(_, row)| {
                row.contains(&format!(
                    "{sentence}  {time}  {}",
                    &head[..head.len().min(7)]
                ))
            })
            .unwrap_or_else(|| panic!("{sentence} after row {after}:\n{screen}"));
        after = found.0 + 1;
    }
    // No bare name of an event is left.
    assert!(!screen.contains("review_requested"), "{screen}");
}

#[test]
fn a_line_of_activity_clips_its_sentence_and_keeps_the_time_and_the_commit_from_60_columns() {
    let f = ledger();
    let id = f.mission_scoped("Held long", &[], &[]);
    f.declare(
        id,
        vec![
            Declaration::Validate,
            Declaration::Hold {
                reason: "a reason that is far too long to fit on one line of sixty columns"
                    .to_owned(),
                next: "minifactory show MIS-0010".to_owned(),
            },
        ],
    );
    let output = f
        .here(|| crate::read::log(Some(&id.to_string())))
        .expect("the log");
    let held = output
        .lines()
        .iter()
        .find(|line| line.starts_with("event ") && line.contains(" held "))
        .cloned()
        .expect("the held event");
    let fields: Vec<&str> = held.split(' ').collect();
    let (time, head) = (fields[3], &fields[4][..fields[4].len().min(7)]);
    let mut app = opened(&f, '4', &id.to_string());
    press_all(&mut app, tabs(1));
    // 96 columns: the card is inset by one and the properties take 30, which leaves the
    // tab 60 columns.
    let screen = shown(&app, 96, 30);
    let row = screen
        .lines()
        .find(|row| row.contains("held it:"))
        .unwrap_or_else(|| panic!("the held sentence:\n{screen}"));
    assert!(row.contains(&format!("{time}  {head}")), "{row}");
    assert!(row.contains('…'), "{row}");
}

// Milestone 2: the session ticket.

const AGENT: &str = "123e4567-e89b-42d3-a456-426614174000";
const EARLIER: &str = "aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee";
const STRANGER: &str = "99999999-9999-4999-9999-999999999999";

/// The rows of the properties card, with the glyph and the wrapped lines of a row as they
/// are drawn.
fn properties(screen: &str) -> Vec<String> {
    card_rows(screen, "Properties")
}

/// Whether `words` come in this order among the rows.
fn in_order(rows: &[String], words: &[String]) -> bool {
    let mut after = 0;
    for word in words {
        let Some(at) = rows
            .iter()
            .enumerate()
            .skip(after)
            .find(|(_, row)| row.contains(word.as_str()))
            .map(|(at, _)| at)
        else {
            return false;
        };
        after = at + 1;
    }
    true
}

/// MIS-0001 with an earlier coder session, and a coder session that resumed it, at round 2,
/// with a drive holding one file and an open question. Gives the later one.
fn resumed_pair(f: &Fixture) -> (String, String) {
    let mission = mission_id("MIS-0001");
    let now = f.now.as_unix_seconds();
    let earlier = f.session_detailed(
        mission,
        Role::Coder,
        now - 4000,
        (Some(EARLIER), None, None),
    );
    let later = f.session_detailed(
        mission,
        Role::Coder,
        now - 100,
        (Some(AGENT), Some(EARLIER), Some(2)),
    );
    f.session_drive(later, &[("notes.md", "a saved note\n")]);
    f.ask(mission, later, "Which parser?");
    (earlier.to_string(), later.to_string())
}

#[test]
fn a_session_ticket_shows_its_facts_in_order_with_readable_dates() {
    let f = ledger();
    let (earlier, later) = resumed_pair(&f);
    let app = opened(&f, '5', &later);
    let screen = shown(&app, 200, 50);
    let rows = properties(&screen);
    let session = f
        .store
        .read::<minifactory_model::Session>(later.parse().expect("id"))
        .expect("reads")
        .expect("exists")
        .snapshot;
    let drive = super::model::read(&f.store, f.now)
        .expect("reads")
        .ledger
        .drives
        .iter()
        .find(|info| info.drive.session == Some(session.id))
        .map(|info| info.drive.id.to_string())
        .expect("its drive");
    let words: Vec<String> = [
        "coder",
        "MIS-0001  Running one",
        "round 2",
        "agent",
        &format!("resumed from {earlier}"),
        &format!("drive {drive}"),
        "waits on QST-",
        "laptop",
        &format!("started {}", crate::time::readable(session.started_at)),
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    assert!(in_order(&rows, &words), "{rows:?}\n{screen}");
    // The agent session id is long: it wraps in the card and is whole across its lines.
    let joined: String = rows.join("").replace(' ', "");
    assert!(joined.contains(AGENT), "{rows:?}");
    // It has not ended: no `ended` row.
    assert!(!rows.iter().any(|row| row.contains("ended ")), "{rows:?}");
}

#[test]
fn an_ended_session_shows_when_it_ended_after_when_it_started() {
    let f = ledger();
    let app = opened(&f, '5', "SES-0003");
    let rows = properties(&shown(&app, 200, 50));
    let session = f
        .store
        .read::<minifactory_model::Session>("SES-0003".parse().expect("id"))
        .expect("reads")
        .expect("exists")
        .snapshot;
    let ended = session.end.expect("ended").at();
    let words = [
        format!("started {}", crate::time::readable(session.started_at)),
        format!("ended {}", crate::time::readable(ended)),
        "exit 0".to_owned(),
    ];
    assert!(in_order(&rows, &words), "{rows:?}");
}

#[test]
fn a_session_without_round_agent_resume_drive_or_question_shows_none_of_those_rows() {
    let f = ledger();
    let app = opened(&f, '5', "SES-0002");
    let rows = properties(&shown(&app, 200, 50));
    for word in ["round ", "agent ", "resumed", "drive ", "waits on"] {
        assert!(
            !rows.iter().any(|row| row.contains(word)),
            "{word}: {rows:?}"
        );
    }
    assert!(
        rows.iter().any(|row| row.contains("MIS-0002  In review")),
        "{rows:?}"
    );
}

#[test]
fn a_resume_of_an_agent_session_no_session_has_names_the_agent_id() {
    let f = ledger();
    let later = f.session_detailed(
        mission_id("MIS-0001"),
        Role::Coder,
        f.now.as_unix_seconds() - 100,
        (None, Some(STRANGER), None),
    );
    let app = opened(&f, '5', &later.to_string());
    let rows = properties(&shown(&app, 200, 50));
    let joined: String = rows.join("").replace(' ', "");
    assert!(
        joined.contains(&format!("resumedfrom{STRANGER}")),
        "{rows:?}"
    );
    assert!(
        !rows.iter().any(|row| row.contains("resumed from SES-")),
        "{rows:?}"
    );
}

#[test]
fn the_steward_session_is_bound_to_the_project() {
    let f = ledger();
    let steward = f.steward_session(f.now.as_unix_seconds() - 100, &[]);
    let mut app = opened(&f, '5', &steward.to_string());
    let rows = properties(&shown(&app, 200, 50));
    assert!(rows.iter().any(|row| row.ends_with("project")), "{rows:?}");
    // Enter opens nothing, and the key line offers nothing to open.
    press_all(&mut app, vec![key(KeyCode::Enter)]);
    assert_eq!(app.tickets.len(), 1);
    let screen = shown(&app, 200, 50);
    assert!(!screen.contains("⏎"), "{screen}");
}

#[test]
fn a_session_ticket_has_a_log_tab_and_a_drive_tab() {
    let f = ledger();
    let (_, later) = resumed_pair(&f);
    let mut app = opened(&f, '5', &later);
    assert_eq!(
        app.tickets.last().expect("a ticket").tabs(),
        ["Log", "Drive"]
    );
    press_all(&mut app, tabs(1));
    let screen = shown(&app, 200, 50);
    assert!(screen.contains("notes.md"), "{screen}");
    let mut app = opened(&f, '5', "SES-0002");
    press_all(&mut app, tabs(1));
    let screen = shown(&app, 200, 50);
    assert!(screen.contains("This session has no drive."), "{screen}");
}

#[test]
fn enter_on_the_log_of_a_session_opens_its_mission_and_esc_goes_back() {
    let f = ledger();
    let mut app = opened(&f, '5', "SES-0001");
    let screen = shown(&app, 200, 50);
    assert!(screen.contains("⏎ mission"), "{screen}");
    press_all(&mut app, vec![key(KeyCode::Enter)]);
    assert_eq!(app.tickets.len(), 2);
    assert_eq!(app.tickets.last().expect("a ticket").id, "MIS-0001");
    press_all(&mut app, vec![key(KeyCode::Esc)]);
    assert_eq!(app.tickets.last().expect("a ticket").id, "SES-0001");
    // On the Drive tab Enter does not open the mission.
    press_all(&mut app, tabs(1));
    let screen = shown(&app, 200, 50);
    assert!(!screen.contains("⏎ mission"), "{screen}");
}

// Milestone 3: the initiative's Gathers tab and the question's links and rule.

fn id_of(f: &Fixture, title: &str) -> String {
    super::model::read(&f.store, f.now)
        .expect("reads")
        .ledger
        .notes
        .iter()
        .find(|note| note.title == title)
        .map(|note| note.id.clone())
        .unwrap_or_else(|| panic!("{title}"))
}

#[test]
fn an_initiative_has_its_overview_gathers_and_missions_in_that_order() {
    let f = ledger();
    let app = opened(&f, '3', "Active initiative");
    assert_eq!(
        app.tickets.last().expect("a ticket").tabs(),
        ["Overview", "Gathers", "Missions"]
    );
}

#[test]
fn gathers_lists_each_linked_record_and_enter_opens_it_but_not_one_the_ledger_lacks() {
    let f = ledger();
    let defect = id_of(&f, "a live defect");
    let question = super::model::read(&f.store, f.now)
        .expect("reads")
        .ledger
        .questions
        .iter()
        .find(|question| question.first_line() == "Which grammar?")
        .map(|question| question.id.to_string())
        .expect("the open question");
    f.initiative_gathering("Gathering one", &[&defect, &question, "DEF-0099"]);
    let mut app = opened(&f, '3', "Gathering one");
    press_all(&mut app, tabs(1));
    assert_eq!(app.tickets.last().expect("a ticket").tab_name(), "Gathers");
    let screen = shown(&app, 170, 40);
    let rows: Vec<&str> = screen.lines().collect();
    let row = |id: &str| {
        rows.iter()
            .find(|row| row.contains(id))
            .copied()
            .unwrap_or_else(|| panic!("{id}:\n{screen}"))
    };
    // The id, the type word, the status and the title, in that order.
    let defect_row = row(&defect);
    let at = |word: &str| {
        defect_row
            .find(word)
            .unwrap_or_else(|| panic!("{word}: {defect_row}"))
    };
    assert!(
        at(&defect) < at("defect ")
            && at("defect ") < at("open")
            && at("open") < at("a live defect"),
        "{defect_row}"
    );
    let question_row = row(&question);
    let at = |word: &str| {
        question_row
            .find(word)
            .unwrap_or_else(|| panic!("{word}: {question_row}"))
    };
    assert!(
        at("question") < at("open") && at("open") < at("Which grammar?"),
        "{question_row}"
    );
    assert!(
        row("DEF-0099").contains("DEF-0099  not in the store"),
        "{screen}"
    );
    // Enter opens the selected record over the initiative, and Esc comes back.
    press_all(&mut app, vec![key(KeyCode::Enter)]);
    assert_eq!(app.tickets.last().expect("a ticket").id, defect);
    press_all(
        &mut app,
        vec![key(KeyCode::Esc), key(KeyCode::Down), key(KeyCode::Enter)],
    );
    assert_eq!(app.tickets.last().expect("a ticket").id, question);
    press_all(
        &mut app,
        vec![key(KeyCode::Esc), key(KeyCode::Down), key(KeyCode::Enter)],
    );
    // The id the ledger lacks opens nothing.
    assert_eq!(app.tickets.len(), 1);
    assert_eq!(app.tickets.last().expect("a ticket").tab_name(), "Gathers");
}

#[test]
fn an_initiative_that_gathers_nothing_says_so() {
    let f = ledger();
    let mut app = opened(&f, '3', "Active initiative");
    press_all(&mut app, tabs(1));
    let screen = shown(&app, 170, 40);
    assert!(
        screen.contains("This initiative gathers no note."),
        "{screen}"
    );
}

fn linked_question(f: &Fixture) {
    use minifactory_model::note::NoteLink;
    f.question_linked(
        mission_id("MIS-0001"),
        "SES-0001".parse().expect("id"),
        "Linked question?",
        vec![
            NoteLink::Entity("MIS-0001".parse().expect("id")),
            NoteLink::Code {
                path: "src/lib.rs".to_owned(),
                commit: "abc1234".to_owned(),
            },
            NoteLink::Drive {
                drive: "DRV-0001".parse().expect("id"),
                path: "a.txt".to_owned(),
            },
        ],
        Some("stale-notes"),
    );
}

#[test]
fn a_question_written_by_a_rule_shows_the_rule_and_its_links_and_enter_opens_one() {
    let f = ledger();
    linked_question(&f);
    let mut app = opened(&f, '9', "Linked question?");
    let screen = shown(&app, 170, 40);
    let rows = properties(&screen);
    assert!(
        in_order(
            &rows,
            &[
                "asked by the coder".to_owned(),
                "rule stale-notes".to_owned()
            ]
        ),
        "{rows:?}"
    );
    let lines: Vec<&str> = screen.lines().collect();
    let at = |word: &str| {
        lines
            .iter()
            .position(|line| line.contains(word))
            .unwrap_or_else(|| panic!("{word}:\n{screen}"))
    };
    let links = at("Links");
    assert!(at("Linked question?") < links, "{screen}");
    assert!(links < at("MIS-0001  Running one"), "{screen}");
    assert!(
        at("MIS-0001  Running one") < at("src/lib.rs at abc1234"),
        "{screen}"
    );
    assert!(at("DRV-0001:a.txt") > links, "{screen}");
    // The answer line stays last, after the links.
    assert!(
        at("Answer QST-") > at("DRV-0001:a.txt").max(at("src/lib.rs at abc1234")),
        "{screen}"
    );
    press_all(&mut app, vec![key(KeyCode::Enter)]);
    assert_eq!(app.tickets.last().expect("a ticket").id, "MIS-0001");
    // Only the links that open a ticket are selected: the code link is skipped.
    press_all(
        &mut app,
        vec![
            key(KeyCode::Esc),
            key(KeyCode::Down),
            key(KeyCode::Down),
            key(KeyCode::Enter),
        ],
    );
    assert_eq!(app.tickets.last().expect("a ticket").id, "DRV-0001");
}

#[test]
fn a_question_with_no_rule_and_no_link_shows_neither_and_a_still_answers() {
    let f = ledger();
    let mut app = opened(&f, '9', "Which grammar?");
    let screen = shown(&app, 170, 40);
    assert!(!screen.contains("rule "), "{screen}");
    assert!(!screen.contains("Links"), "{screen}");
    press_all(&mut app, vec![key(KeyCode::Char('a'))]);
    press_all(&mut app, vec![key(KeyCode::Char('x'))]);
    let screen = shown(&app, 170, 40);
    assert!(
        screen
            .lines()
            .any(|line| line.contains('x') && line.contains('▏')),
        "{screen}"
    );
}

// Milestone 4: the drive ticket.

/// A drive of `scope` named `name`, changed by `change` before it is stored.
fn stored_drive(
    f: &Fixture,
    name: &str,
    scope: minifactory_model::Scope,
    change: impl FnOnce(&mut minifactory_model::Drive),
) -> minifactory_model::DriveId {
    use minifactory_model::{Drive, DriveId, Layout};
    let human = crate::drive::role_of(crate::actor::Actor::Human);
    let id = f.store.allocate::<DriveId>(human).expect("id");
    let mut drive = Drive::new(id, name, scope, Layout::Free);
    change(&mut drive);
    f.store
        .append::<Drive>(id, None, &Record::Created(drive), human)
        .expect("drive");
    id
}

fn drive_rows(f: &Fixture, name: &str) -> (Vec<String>, String) {
    let app = opened(f, '6', name);
    let screen = shown(&app, 170, 40);
    assert!(!screen.contains("lifetime"), "{name}:\n{screen}");
    (properties(&screen), screen)
}

#[test]
fn a_drive_says_what_it_is_bound_to_by_its_scope_and_never_its_lifetime() {
    let f = ledger();
    // The project drive, the initiative drive of INI-0002 and the session drive of SES-0001.
    for (name, bound) in [
        ("project drive", "bound to the project"),
        ("INI-0002", "bound to INI-0002"),
        ("session drive", "bound to SES-0001"),
    ] {
        let (rows, screen) = drive_rows(&f, name);
        let scope = rows
            .iter()
            .position(|row| row.contains(" scope"))
            .expect(&screen);
        assert!(rows[scope + 1].contains(bound), "{name}: {rows:?}");
    }
    // A mission drive that no mission owns.
    let (rows, _) = drive_rows(&f, "mission drive");
    assert!(
        rows.iter().any(|row| row.contains("bound to no mission")),
        "{rows:?}"
    );
    // One a mission owns.
    let human = crate::drive::role_of(crate::actor::Actor::Human);
    let mission = f.store.allocate::<MissionId>(human).expect("id");
    let drive = f
        .store
        .allocate::<minifactory_model::DriveId>(human)
        .expect("id");
    let mut definition = Mission::new(mission, "Owner").with_body("Body.\n");
    definition.drive = Some(drive);
    f.store
        .create_mission_with_drive(
            &definition,
            &minifactory_model::Drive::for_mission(drive, mission),
            human,
        )
        .expect("created");
    let (rows, _) = drive_rows(&f, &mission.to_string());
    assert!(
        rows.iter()
            .any(|row| row.contains(&format!("bound to {mission}"))),
        "{rows:?}"
    );
}

#[test]
fn a_drive_shows_its_caps_as_drive_caps_words_them() {
    use minifactory_model::Scope;
    use minifactory_model::drive::DriveCaps;
    let f = ledger();
    stored_drive(&f, "capped", Scope::Project, |drive| {
        drive.caps = Some(DriveCaps {
            bytes: 5000,
            files: 7,
        });
    });
    stored_drive(&f, "old stored", Scope::Project, |drive| drive.caps = None);
    let (rows, _) = drive_rows(&f, "capped");
    assert!(
        rows.iter()
            .any(|row| row.ends_with("caps 5000 bytes, 7 files")),
        "{rows:?}"
    );
    // Stored before caps: those of its name.
    let words = crate::drive::caps_text(DriveCaps::for_name("old stored"));
    let (rows, _) = drive_rows(&f, "old stored");
    assert!(
        rows.iter()
            .any(|row| row.ends_with(&format!("caps {words}"))),
        "{rows:?}"
    );
}
