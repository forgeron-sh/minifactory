//! MIS-0102: the tickets of DEC-0060, played with scripted keys on stores made as the other
//! tests of the view make them.

use crossterm::event::KeyEvent;
use minifactory_model::Timestamp;

use super::act_tests::{cat, k, play, typed};
use super::app::App;
use super::ledger::{decisions, drives, initiatives, notes, questions};
use super::ledger_tests::ledger;
use super::model::{Snapshot, read};
use super::pages::{missions, sessions};
use super::screen_tests::{key, screen_of};
use super::shell_tests::{app_of, press_all, render};
use super::tests::Fixture;
use super::ticket::Kind;
use crossterm::event::KeyCode;

/// The ids of the rows of the page `digit`, in the order the list layout shows them.
pub(super) fn ids_of(snapshot: &Snapshot, now: Timestamp, digit: char) -> Vec<(String, String)> {
    let pair = |id: &str, title: &str| (id.to_owned(), title.to_owned());
    match digit {
        '3' => initiatives(snapshot)
            .iter()
            .map(|row| pair(&row.id, &row.title))
            .collect(),
        '4' => missions(snapshot, now)
            .iter()
            .flatten()
            .map(|card| pair(&card.id, &card.title))
            .collect(),
        '5' => sessions(snapshot, now)
            .iter()
            .flatten()
            .map(|card| pair(&card.id, &card.mission_title))
            .collect(),
        '6' => drives(snapshot, now)
            .iter()
            .map(|row| pair(&row.id, &row.name))
            .collect(),
        '7' => notes(snapshot, now)
            .iter()
            .map(|row| pair(&row.id, &row.title))
            .collect(),
        '8' => decisions(snapshot)
            .iter()
            .map(|row| pair(&row.id, &row.title))
            .collect(),
        '9' => questions(snapshot, now)
            .iter()
            .map(|row| pair(&row.id, &row.title))
            .collect(),
        other => panic!("no page {other}"),
    }
}

/// The keys that show the page of `digit` and put the selection on the row whose id or
/// title is `needle`, then press Enter. Missions and Sessions are read as lists.
pub(super) fn open_keys(f: &Fixture, digit: char, needle: &str) -> Vec<KeyEvent> {
    let snapshot = read(&f.store, f.now).expect("reads");
    let rows = ids_of(&snapshot, f.now, digit);
    let row = rows
        .iter()
        .position(|(id, title)| id == needle || title == needle)
        .unwrap_or_else(|| panic!("{needle} is not on page {digit}: {rows:?}"));
    let mut keys = typed(&digit.to_string());
    if matches!(digit, '4' | '5') {
        keys.push(k('t'));
    }
    keys.extend(std::iter::repeat_n(key(KeyCode::Down), row));
    keys.push(key(KeyCode::Enter));
    keys
}

pub(super) fn opened(f: &Fixture, digit: char, needle: &str) -> App {
    let mut app = app_of(f);
    f.here(|| press_all(&mut app, open_keys(f, digit, needle)));
    app
}

/// The rows of `screen` that are inside the card, which starts at `top` and `left`.
fn card_lines(screen: &str, top: usize, left: usize, rows: usize) -> Vec<String> {
    screen
        .lines()
        .skip(top)
        .take(rows)
        .map(|line| line.chars().skip(left).collect())
        .collect()
}

#[test]
fn enter_opens_the_ticket_of_each_kind_with_its_glyph_and_title_on_the_first_lines() {
    let f = ledger();
    // (page, row, kind, state glyph, title)
    let cases = [
        ('4', "MIS-0001", Kind::Mission, "○", "Running one"),
        ('4', "MIS-0005", Kind::Mission, "◌", "Draft one"),
        ('5', "SES-0001", Kind::Session, "◍", "Coder of Running one"),
        ('5', "SES-0003", Kind::Session, "✓", "Fixer of In review"),
        ('6', "project drive", Kind::Drive, "▣", "project drive"),
        ('8', "Proposed one", Kind::Decision, "◇", "Proposed one"),
        ('9', "Which grammar?", Kind::Question, "◆", "Which grammar?"),
        ('9', "Which format?", Kind::Question, "✓", "Which format?"),
        (
            '3',
            "Active initiative",
            Kind::Initiative,
            "◍",
            "Active initiative",
        ),
        (
            '3',
            "Draft initiative",
            Kind::Initiative,
            "○",
            "Draft initiative",
        ),
        ('7', "a live debt", Kind::Note, "✎", "a live debt"),
        ('7', "a live alert", Kind::Note, "✎", "a live alert"),
    ];
    for (digit, needle, kind, glyph, title) in cases {
        let app = opened(&f, digit, needle);
        let top = app
            .tickets
            .last()
            .unwrap_or_else(|| panic!("{needle}: no ticket open"));
        assert_eq!(top.kind, kind, "{needle}");
        assert_eq!(app.tickets.len(), 1, "{needle}");
        let screen = screen_of(&render(&app, 170, 40, false));
        let first = card_lines(&screen, 1, 4, 7).join("\n");
        assert!(
            first.contains(&format!("{glyph} {title}")),
            "{needle}: {glyph} {title} on the first lines:\n{screen}"
        );
        assert!(first.contains(&top.id), "{needle}: {first}");
    }
}

#[test]
fn an_inbox_row_that_is_no_listed_kind_opens_a_ticket_too() {
    // A draft initiative waits on the human and has no act, but it has a ticket.
    let f = ledger();
    let snapshot = read(&f.store, f.now).expect("reads");
    let row = super::pages::inbox(&snapshot, f.now)
        .iter()
        .position(|row| row.id.starts_with("INI-"))
        .expect("a draft initiative waits");
    let mut keys = typed("2");
    keys.extend(std::iter::repeat_n(key(KeyCode::Down), row));
    keys.push(key(KeyCode::Enter));
    let mut app = app_of(&f);
    f.here(|| press_all(&mut app, keys));
    let top = app.tickets.last().expect("a ticket");
    assert_eq!(top.kind, Kind::Initiative);
}

#[test]
fn esc_closes_the_ticket_and_the_page_behind_it_is_there() {
    let f = ledger();
    let mut app = opened(&f, '8', "Proposed one");
    assert_eq!(app.tickets.len(), 1);
    press_all(&mut app, vec![key(KeyCode::Esc)]);
    assert!(app.tickets.is_empty());
    let screen = screen_of(&render(&app, 170, 40, false));
    assert!(screen.contains("Decisions"), "{screen}");
    assert!(screen.contains("Proposed one"), "{screen}");
    // Esc with nothing open does nothing.
    press_all(&mut app, vec![key(KeyCode::Esc)]);
    assert!(app.tickets.is_empty());
}

// Milestone 2: the mission, session and initiative tickets.

fn names_after(app: &mut App, event: KeyEvent, times: usize) -> Vec<&'static str> {
    (0..times)
        .map(|_| {
            press_all(app, vec![event]);
            let ticket = app.tickets.last().expect("a ticket");
            ticket.tabs()[ticket.tab]
        })
        .collect()
}

#[test]
fn tab_and_shift_tab_wrap_on_a_mission_ticket() {
    let f = ledger();
    let mut app = opened(&f, '4', "MIS-0002");
    let top = app.tickets.last().expect("a ticket");
    assert_eq!(
        top.tabs(),
        ["Overview", "Activity", "Sessions", "Live", "Drive"]
    );
    assert_eq!(top.tab, 0);
    assert_eq!(
        names_after(&mut app, key(KeyCode::Tab), 6),
        [
            "Activity", "Sessions", "Live", "Drive", "Overview", "Activity"
        ]
    );
    // Back to the first, then the other way round, around the first tab.
    press_all(&mut app, vec![key(KeyCode::BackTab)]);
    assert_eq!(app.tickets.last().expect("a ticket").tab, 0);
    assert_eq!(
        names_after(&mut app, key(KeyCode::BackTab), 6),
        ["Drive", "Live", "Sessions", "Activity", "Overview", "Drive"]
    );
    // The strip names them all, and the one shown is the current one.
    let screen = screen_of(&render(&app, 170, 40, false));
    for name in ["Overview", "Activity", "Sessions", "Live", "Drive"] {
        assert!(screen.contains(&format!(" {name} ")), "{name}:\n{screen}");
    }
}

#[test]
fn the_current_tab_is_the_one_highlighted() {
    let f = ledger();
    let mut app = opened(&f, '4', "MIS-0002");
    press_all(&mut app, vec![key(KeyCode::Tab), key(KeyCode::Tab)]);
    let terminal = render(&app, 170, 40, true);
    let buffer = terminal.backend().buffer();
    // The text of the cells that have the selection's background, in the strip.
    let marked: String = (0..buffer.area.height)
        .flat_map(|y| (0..buffer.area.width).map(move |x| (x, y)))
        .filter(|(x, y)| {
            buffer[(*x, *y)].bg == ratatui::style::Color::Indexed(237) && *y == 7 && *x > 4
        })
        .map(|(x, y)| buffer[(x, y)].symbol().to_owned())
        .collect();
    assert_eq!(marked.trim(), "Sessions", "{marked:?}");
}

#[test]
fn enter_on_a_session_of_the_sessions_tab_opens_its_ticket_and_esc_goes_back_twice() {
    let f = ledger();
    let mut app = opened(&f, '4', "MIS-0002");
    press_all(&mut app, vec![key(KeyCode::Tab), key(KeyCode::Tab)]);
    let screen = screen_of(&render(&app, 170, 40, false));
    // The four columns of the Sessions page, with the mission's sessions in them.
    for column in ["Running", "Waiting", "Ended", "Failed"] {
        assert!(screen.contains(column), "{column}:\n{screen}");
    }
    assert!(
        screen.contains("SES-0002") && screen.contains("SES-0003"),
        "{screen}"
    );
    press_all(&mut app, vec![key(KeyCode::Enter)]);
    assert_eq!(app.tickets.len(), 2);
    let top = app.tickets.last().expect("a ticket");
    assert_eq!((top.kind, top.id.as_str()), (Kind::Session, "SES-0002"));
    // Esc closes the top one only: the mission ticket is where it was left.
    press_all(&mut app, vec![key(KeyCode::Esc)]);
    assert_eq!(app.tickets.len(), 1);
    let top = app.tickets.last().expect("a ticket");
    assert_eq!(
        (top.kind, top.id.as_str(), top.tab),
        (Kind::Mission, "MIS-0002", 2)
    );
    // Down goes to the next session, which is the other one.
    press_all(&mut app, vec![key(KeyCode::Down), key(KeyCode::Enter)]);
    assert_eq!(app.tickets.last().expect("a ticket").id, "SES-0003");
    press_all(&mut app, vec![key(KeyCode::Esc), key(KeyCode::Esc)]);
    assert!(app.tickets.is_empty());
    let screen = screen_of(&render(&app, 170, 40, false));
    assert!(screen.contains("Missions"), "{screen}");
}

#[test]
fn a_mission_without_a_session_says_so_in_its_sessions_tab() {
    let f = ledger();
    let mut app = opened(&f, '4', "MIS-0005");
    press_all(&mut app, vec![key(KeyCode::Tab), key(KeyCode::Tab)]);
    let screen = screen_of(&render(&app, 170, 40, false));
    assert!(screen.contains("No session yet."), "{screen}");
    // Enter on nothing opens nothing.
    press_all(&mut app, vec![key(KeyCode::Enter)]);
    assert_eq!(app.tickets.len(), 1);
}

/// The plain lines of `minifactory log id` that are events.
fn log_events(f: &Fixture, id: &str) -> Vec<Vec<String>> {
    let output = f
        .here(|| crate::read::log(Some(id)))
        .expect("the log of the mission");
    output
        .lines()
        .iter()
        .filter(|line| line.starts_with("event "))
        .map(|line| line.split(' ').map(str::to_owned).collect())
        .collect()
}

#[test]
fn the_activity_tab_lists_the_events_of_log_newest_first() {
    for (f, id) in [
        (ledger(), "MIS-0002"),
        (ledger(), "MIS-0001"),
        (super::act_tests::acting(), "MIS-0007"),
    ] {
        let events = log_events(&f, id);
        assert!(events.len() >= 2, "{id}: {events:?}");
        let mut app = opened(&f, '4', id);
        press_all(&mut app, vec![key(KeyCode::Tab)]);
        let screen = screen_of(&render(&app, 170, 50, false));
        let lines: Vec<&str> = screen.lines().collect();
        // Newest first: the last event of `log` is the first one shown.
        let mut after = 0;
        for event in events.iter().rev() {
            // event <id> <name> <time> <head> <actor>
            let [_, event_id, name, time, head, actor] = event.as_slice() else {
                panic!("{event:?}");
            };
            assert_eq!(event_id, id);
            let found = lines
                .iter()
                .enumerate()
                .skip(after)
                .find(|(_, line)| {
                    let mut from = 0;
                    [name, actor, time, head].iter().all(|word| {
                        line.get(from..)
                            .and_then(|rest| rest.find(word.as_str()))
                            .is_some_and(|at| {
                                from += at + word.len();
                                true
                            })
                    })
                })
                .unwrap_or_else(|| panic!("{event:?} after row {after}:\n{screen}"));
            after = found.0 + 1;
        }
    }
}

#[test]
fn the_overview_shows_the_body_the_milestones_with_their_boxes_and_the_fix_items_under_their_round()
{
    let f = super::act_tests::acting();
    // A mission whose milestone is done, and three rounds of fix.
    let app = opened(&f, '4', "MIS-0007");
    let screen = screen_of(&render(&app, 170, 50, false));
    assert!(screen.contains("Show it."), "the body:\n{screen}");
    let at = |word: &str| {
        screen
            .lines()
            .position(|line| line.contains(word))
            .unwrap_or_else(|| panic!("{word}:\n{screen}"))
    };
    assert!(at("Done when") < at("☑ a milestone"), "{screen}");
    assert!(at("☑ a milestone") < at("Fix round 1"), "{screen}");
    assert!(at("Fix round 1") < at("☑ finding 1"), "{screen}");
    assert!(at("☑ finding 1") < at("Fix round 2"), "{screen}");
    assert!(at("Fix round 2") < at("☑ finding 2"), "{screen}");
    // A milestone not done has an empty box, and a mission with no fix item has no round.
    let app = opened(&f, '4', "MIS-0001");
    let screen = screen_of(&render(&app, 170, 50, false));
    assert!(screen.contains("☐ a milestone"), "{screen}");
    assert!(!screen.contains("Fix round"), "{screen}");
    // The ids are there too, after the title, as the prototype draws them.
    assert!(screen.contains("MIL-"), "{screen}");
}

#[test]
fn the_overview_reads_the_store_of_the_snapshot_and_not_the_process_directory() {
    let f = ledger();
    let other = super::tests::Fixture::empty();
    other.mission("Somebody else's mission", 1);
    let mut app = app_of(&f);
    other.here(|| press_all(&mut app, open_keys(&f, '4', "MIS-0002")));
    let screen = screen_of(&render(&app, 170, 40, false));
    assert!(
        screen.contains("Show it.") && screen.contains("☑ a milestone"),
        "{screen}"
    );
    // And again with a new reading, still from the repository of the snapshot.
    let again = read(&f.store, f.now).expect("reads");
    other.here(|| app.refresh(again));
    let screen = screen_of(&render(&app, 170, 40, false));
    assert!(screen.contains("☑ a milestone"), "{screen}");
}

/// The log file of `session`, on this machine.
fn log_file(f: &Fixture, session: &str) -> std::path::PathBuf {
    crate::logs::path(f.store.common_dir(), session.parse().expect("a session id"))
}

fn append(path: &std::path::Path, text: &str) {
    use std::io::Write;
    std::fs::create_dir_all(path.parent().expect("a folder")).expect("folder");
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .expect("log");
    file.write_all(text.as_bytes()).expect("written");
}

#[test]
fn the_live_tab_follows_the_log_of_a_running_session() {
    let f = ledger();
    let log = log_file(&f, "SES-0001");
    append(&log, "first line\nsecond line\n");
    let mut app = opened(&f, '4', "MIS-0001");
    press_all(&mut app, typed_tabs(3));
    assert_eq!(app.tickets.last().expect("a ticket").tab, 3);
    let screen = screen_of(&render(&app, 170, 40, false));
    assert!(
        screen.contains("first line") && screen.contains("second line"),
        "{screen}"
    );
    assert!(screen.contains("SES-0001"), "{screen}");
    assert!(!screen.contains("third line"), "{screen}");
    // Appended after the ticket opened: the next reading shows it, after the others.
    append(&log, "third line\n");
    app.refresh(read(&f.store, f.now).expect("reads"));
    let screen = screen_of(&render(&app, 170, 40, false));
    let at = |word: &str| screen.lines().position(|line| line.contains(word));
    assert!(at("third line").is_some(), "{screen}");
    assert!(at("second line") < at("third line"), "{screen}");
}

fn typed_tabs(count: usize) -> Vec<KeyEvent> {
    std::iter::repeat_n(key(KeyCode::Tab), count).collect()
}

#[test]
fn the_live_tab_says_so_when_no_session_runs() {
    let f = ledger();
    // MIS-0004 is done; MIS-0005 is a draft.
    for id in ["MIS-0004", "MIS-0005"] {
        let mut app = opened(&f, '4', id);
        press_all(&mut app, typed_tabs(3));
        let screen = screen_of(&render(&app, 170, 40, false));
        assert!(
            screen.contains("No session is running for this mission."),
            "{id}:\n{screen}"
        );
    }
}

#[test]
fn a_session_ticket_shows_its_log_and_its_facts() {
    let f = ledger();
    append(&log_file(&f, "SES-0001"), "building\nall green\n");
    // An ended session whose log is only kept in the store (DEC-0039): the file is not here.
    f.store
        .write_log(
            "SES-0003".parse().expect("id"),
            b"kept one\nkept two\n",
            minifactory_model::Role::Fixer,
        )
        .expect("kept");
    let session = |id: &str| {
        f.store
            .read::<minifactory_model::Session>(id.parse().expect("id"))
            .expect("reads")
            .expect("exists")
            .snapshot
    };
    let running = opened(&f, '5', "SES-0001");
    let screen = screen_of(&render(&running, 170, 40, false));
    assert!(
        screen.contains("building") && screen.contains("all green"),
        "{screen}"
    );
    let facts = session("SES-0001");
    for word in [
        "coder".to_owned(),
        "laptop".to_owned(),
        "MIS-0001".to_owned(),
        crate::time::utc(facts.started_at),
        super::model::span(f.now.as_unix_seconds() - facts.started_at.as_unix_seconds()),
    ] {
        assert!(screen.contains(&word), "{word}:\n{screen}");
    }
    let ended = opened(&f, '5', "SES-0003");
    let screen = screen_of(&render(&ended, 170, 40, false));
    assert!(
        screen.contains("kept one") && screen.contains("kept two"),
        "{screen}"
    );
    assert!(
        screen.contains("fixer") && screen.contains("desk"),
        "{screen}"
    );
    assert!(screen.contains("exit 0"), "how it ended:\n{screen}");
    // A session with no log anywhere says so.
    let silent = opened(&f, '5', "SES-0002");
    let screen = screen_of(&render(&silent, 170, 40, false));
    assert!(screen.contains("has no log"), "{screen}");
}

#[test]
fn an_initiative_ticket_has_its_overview_and_its_missions() {
    let f = ledger();
    let mut app = opened(&f, '3', "Active initiative");
    let screen = screen_of(&render(&app, 170, 40, false));
    assert!(screen.contains("A goal."), "the goal:\n{screen}");
    assert!(screen.contains("▮▮▮▮▮▯▯▯▯▯"), "the bar:\n{screen}");
    assert!(
        screen.contains("2/4 merged"),
        "progress in the properties:\n{screen}"
    );
    press_all(&mut app, vec![key(KeyCode::Tab)]);
    assert_eq!(app.tickets.last().expect("a ticket").tab, 1);
    let screen = screen_of(&render(&app, 170, 40, false));
    // Four missions of the initiative, as rows with their glyph, id and title.
    let rows = screen
        .lines()
        .filter(|line| line.contains("A mission"))
        .count();
    assert_eq!(rows, 4, "{screen}");
    press_all(&mut app, vec![key(KeyCode::Down), key(KeyCode::Enter)]);
    assert_eq!(app.tickets.len(), 2);
    let top = app.tickets.last().expect("a ticket");
    assert_eq!(top.kind, Kind::Mission);
    // The second mission of the initiative, by identifier.
    assert_eq!(top.id, "MIS-0008");
    press_all(&mut app, vec![key(KeyCode::Esc)]);
    assert_eq!(app.tickets.last().expect("a ticket").id, "INI-0002");
}

/// A question asked on `mission` by `session` at `asked`, with the text `text`.
fn ask_at(f: &Fixture, text: &str, asked: u64) -> minifactory_model::QuestionId {
    let human = crate::drive::role_of(crate::actor::Actor::Human);
    let id = f
        .store
        .allocate::<minifactory_model::QuestionId>(human)
        .expect("id");
    let question = minifactory_model::Question::ask(
        id,
        "MIS-0003".parse().expect("id"),
        "SES-0001".parse().expect("id"),
        minifactory_model::Role::Coder,
        text,
        Vec::new(),
        Timestamp::from_unix_seconds(asked),
    )
    .expect("question");
    f.store
        .append::<minifactory_model::Question>(
            id,
            None,
            &minifactory_store::Record::Created(question),
            human,
        )
        .expect("asked");
    id
}

#[test]
fn a_on_a_mission_ticket_answers_its_oldest_open_question() {
    use super::act::Act;
    use super::app::{Flow, Mode};
    // MIS-0003 has QST-0001, asked five seconds ago; the second is older, though its
    // identifier is higher.
    let f = ledger();
    let older = ask_at(&f, "The older one?", f.now.as_unix_seconds() - 500);
    let mut app = opened(&f, '4', "MIS-0003");
    assert_eq!(app.press(k('a')), Flow::Continue);
    let Mode::Typing(typing) = &app.mode else {
        panic!("a opens the answer line: {:?}", app.mode);
    };
    assert_eq!(typing.id, older.to_string());
    press_all(&mut app, typed("yes"));
    press_all(&mut app, vec![key(KeyCode::Enter)]);
    let Mode::Confirm(Act::Answer { id, text }) = &app.mode else {
        panic!("Enter asks for the confirmation: {:?}", app.mode);
    };
    assert_eq!((id.as_str(), text.as_str()), (&*older.to_string(), "yes"));
    // The act is carried out, and only that question is answered.
    assert!(matches!(app.press(k('y')), Flow::Carry(_)));
    let screen = play(
        &f,
        cat(vec![
            open_keys(&f, '4', "MIS-0003"),
            typed("a"),
            typed("yes"),
            vec![key(KeyCode::Enter)],
            typed("y"),
        ]),
    );
    assert!(screen.contains(&older.to_string()), "{screen}");
    let answered = |id: &str| {
        f.store
            .read::<minifactory_model::Question>(id.parse().expect("id"))
            .expect("reads")
            .expect("exists")
            .snapshot
            .answer
    };
    assert_eq!(
        answered(&older.to_string()).map(|a| a.text),
        Some("yes".to_owned())
    );
    assert!(answered("QST-0001").is_none(), "the newer one stays open");
}

#[test]
fn a_on_a_mission_ticket_with_no_open_question_does_nothing() {
    use super::app::Mode;
    let f = ledger();
    // MIS-0005 is a draft that asked nothing, MIS-0004 is done.
    for id in ["MIS-0005", "MIS-0004"] {
        let mut app = opened(&f, '4', id);
        press_all(&mut app, typed("a"));
        assert_eq!(app.mode, Mode::Browse, "{id}");
        assert!(app.keys().iter().all(|(key, _)| *key != 'a'), "{id}");
    }
    // On the ticket of a mission that has one, the key line offers it. MIS-0001 has two,
    // asked together, one of which blocks nothing: the lower identifier is the older.
    for (id, question) in [("MIS-0003", "QST-0001"), ("MIS-0001", "QST-0002")] {
        let mut app = opened(&f, '4', id);
        assert!(
            app.keys()
                .iter()
                .any(|(key, what)| (*key, *what) == ('a', "answer"))
        );
        press_all(&mut app, typed("a"));
        let Mode::Typing(typing) = &app.mode else {
            panic!("{id}: {:?}", app.mode);
        };
        assert_eq!(typing.id, question, "{id}");
    }
}

/// What the store says of every record an act can change, with no hash in it.
fn records(f: &Fixture) -> String {
    let snapshot = read(&f.store, f.now).expect("reads");
    let mut lines: Vec<String> = snapshot
        .missions
        .iter()
        .map(|(id, mission)| format!("{id} {} {:?}", mission.state, mission.held))
        .collect();
    lines.extend(
        snapshot
            .ledger
            .decisions
            .iter()
            .map(|decision| format!("{} {}", decision.id, decision.status)),
    );
    lines.extend(snapshot.ledger.questions.iter().map(|question| {
        format!(
            "{} {:?}",
            question.id,
            question.answer.as_ref().map(|answer| answer.text.clone())
        )
    }));
    lines.join("\n")
}

/// The confirmation or result line of the last row of the screen, with the time the act
/// was written left out: it is the clock's, to the second.
fn last_row(screen: &str) -> String {
    screen
        .lines()
        .last()
        .unwrap_or_default()
        .split_whitespace()
        .filter(|word| !(word.ends_with('Z') && word.contains('T')))
        .collect::<Vec<_>>()
        .join(" ")
}

/// The acts of DEC-0028, each as the keys from a page and as the keys from the ticket of the
/// same record: (name, page, row, act keys).
fn acts() -> Vec<(&'static str, char, &'static str, Vec<KeyEvent>)> {
    let mut hold = typed("h");
    hold.extend(typed("no budget"));
    hold.push(key(KeyCode::Enter));
    let mut answer = typed("a");
    answer.extend(typed("ship it"));
    answer.push(key(KeyCode::Enter));
    vec![
        ("answer", '9', "QST-0001", answer),
        ("ready", '4', "MIS-0005", typed("v")),
        ("accept", '8', "DEC-0001", typed("v")),
        ("reject", '8', "DEC-0001", typed("x")),
        ("release", '4', "MIS-0003", typed("u")),
        ("done", '4', "MIS-0007", typed("d")),
        ("abandoned", '4', "MIS-0007", typed("x")),
        ("hold", '4', "MIS-0008", hold),
    ]
}

#[test]
fn acts_from_a_ticket_write_what_the_pages_write() {
    for (name, digit, id, act) in acts() {
        let (from_page, from_ticket) = (super::act_tests::acting(), super::act_tests::acting());
        // The page: the selection on the row, then the act. The ticket: Enter first.
        let ticket_keys = cat(vec![open_keys(&from_ticket, digit, id), act.clone()]);
        let mut on_row = open_keys(&from_page, digit, id);
        on_row.pop();
        let page_keys = cat(vec![on_row, act]);
        let asked_page = last_row(&play(&from_page, page_keys.clone()));
        let asked_ticket = last_row(&play(&from_ticket, ticket_keys.clone()));
        assert!(asked_ticket.contains("[y] run"), "{name}: {asked_ticket}");
        assert_eq!(asked_ticket, asked_page, "{name}: the confirmation line");
        // Nothing is written before `y`.
        let before = records(&from_ticket);
        assert_eq!(before, records(&from_page), "{name}");
        let confirmed = |f: &Fixture, mut keys: Vec<KeyEvent>| {
            keys.push(k('y'));
            last_row(&play(f, keys))
        };
        let line_page = confirmed(&from_page, page_keys);
        let line_ticket = confirmed(&from_ticket, ticket_keys);
        assert_eq!(line_ticket, line_page, "{name}: the result line");
        assert_eq!(
            records(&from_ticket),
            records(&from_page),
            "{name}: the records"
        );
        assert_ne!(
            records(&from_ticket),
            before,
            "{name}: something was written"
        );
    }
}

#[test]
fn read_only_binds_no_act_key_on_any_ticket() {
    use super::app::{Flow, Mode};
    // Rows with the act key each one binds when it is not read-only (the control), then
    // rows that bind none.
    let acting = (
        super::act_tests::acting(),
        vec![
            ('4', "MIS-0005", "v"),
            ('4', "MIS-0003", "ua"),
            ('4', "MIS-0007", "dx"),
            ('4', "MIS-0008", "h"),
            ('8', "DEC-0001", "vx"),
            ('9', "QST-0001", "a"),
            ('4', "MIS-0004", ""),
            ('5', "SES-0001", ""),
        ],
    );
    let ledger = (
        ledger(),
        vec![
            ('6', "project drive", ""),
            ('3', "Active initiative", ""),
            ('7', "a live debt", ""),
            ('7', "a live alert", ""),
        ],
    );
    for (f, cases) in [acting, ledger] {
        let before = super::screen_tests::refs(&f);
        for (digit, row, binds) in cases {
            // Not read-only: the key the row binds starts its act, any other does nothing.
            for act in "avxudh".chars() {
                let mut app = opened(&f, digit, row);
                app.press(k(act));
                let started = app.mode != Mode::Browse;
                assert_eq!(started, binds.contains(act), "{row}: {act} when it acts");
            }
            // Read-only: no key starts anything, and the key line binds none.
            let mut app = app_of(&f).read_only();
            f.here(|| press_all(&mut app, open_keys(&f, digit, row)));
            assert_eq!(app.tickets.len(), 1, "{row}");
            assert!(app.keys().is_empty(), "{row}: the key line binds none");
            for act in "avxudh".chars() {
                assert_eq!(app.press(k(act)), Flow::Continue, "{row}: {act}");
                assert_eq!(app.mode, Mode::Browse, "{row}: {act}");
            }
        }
        assert_eq!(super::screen_tests::refs(&f), before);
    }
}
