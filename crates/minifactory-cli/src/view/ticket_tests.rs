//! MIS-0102: the tickets of DEC-0060, played with scripted keys on stores made as the other
//! tests of the view make them.

use crossterm::event::KeyEvent;
use minifactory_model::Timestamp;

use super::act_tests::{cat, k, play, typed};
use super::app::App;
use super::ledger::{decisions, drives, initiatives};
use super::ledger_tests::ledger;
use super::model::{Snapshot, read};
use super::pages::{Page, inbox, missions, sessions};
use super::screen_tests::{key, screen_of};
use super::shell_tests::{app_of, press_all, render};
use super::tests::{Fixture, keys_to};
use super::ticket::Kind;
use crossterm::event::KeyCode;

/// The page that `digit` named before DEC-0076, as these tests still name them: `9`, the
/// Questions page, is the Inbox, which lists the open questions.
pub(super) fn page_of(digit: char) -> Page {
    match digit {
        '2' | '9' => Page::Inbox,
        '3' => Page::Initiatives,
        '4' => Page::Missions,
        '5' => Page::Sessions,
        '6' => Page::Drives,
        '8' => Page::Decisions,
        other => panic!("no page {other}"),
    }
}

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
        '8' => decisions(snapshot)
            .iter()
            .map(|row| pair(&row.id, &row.title))
            .collect(),
        // Questions have no page of their own any more: the open ones are in the Inbox.
        '2' | '9' => inbox(snapshot, now)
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
    let mut keys = typed(&keys_to(page_of(digit)));
    if matches!(digit, '4' | '5') {
        keys.push(k('t'));
    }
    keys.extend(std::iter::repeat_n(key(KeyCode::Down), row));
    keys.push(key(KeyCode::Enter));
    keys
}

pub(super) fn opened(f: &Fixture, digit: char, needle: &str) -> App {
    let mut app = app_of(f);
    open_into(f, &mut app, digit, needle);
    app
}

/// Opens the ticket of `needle` in `app`: from its row of the page `digit`, or, for a note
/// (`7`) or an answered question (`9`), which no page lists since DEC-0076, as a link of
/// another ticket opens it.
pub(super) fn open_into(f: &Fixture, app: &mut App, digit: char, needle: &str) {
    let snapshot = read(&f.store, f.now).expect("reads");
    let listed = digit != '7'
        && ids_of(&snapshot, f.now, digit)
            .iter()
            .any(|(id, title)| id == needle || title == needle);
    if listed {
        f.here(|| press_all(app, open_keys(f, digit, needle)));
        return;
    }
    let ledger = &snapshot.ledger;
    let id = ledger
        .notes
        .iter()
        .find(|note| note.id == needle || note.title == needle)
        .map(|note| note.id.clone())
        .or_else(|| {
            ledger
                .questions
                .iter()
                .find(|question| {
                    question.id.to_string() == needle || question.first_line() == needle
                })
                .map(|question| question.id.to_string())
        })
        .unwrap_or_else(|| panic!("{needle} is no note or question"));
    let ticket = super::ticket::Ticket::open(&app.snapshot, &id).expect("a ticket");
    app.tickets.push(ticket);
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
        [
            "Phases", "Overview", "Activity", "Sessions", "Live", "Drive"
        ]
    );
    assert_eq!(top.tab, 0);
    assert_eq!(
        names_after(&mut app, key(KeyCode::Tab), 6),
        [
            "Overview", "Activity", "Sessions", "Live", "Drive", "Phases"
        ]
    );
    // Six Tabs are back on the first; then the other way round, around it.
    assert_eq!(app.tickets.last().expect("a ticket").tab, 0);
    assert_eq!(
        names_after(&mut app, key(KeyCode::BackTab), 6),
        [
            "Drive", "Live", "Sessions", "Activity", "Overview", "Phases"
        ]
    );
    // The strip names them all, and the one shown is the current one.
    let screen = screen_of(&render(&app, 170, 40, false));
    for name in [
        "Phases", "Overview", "Activity", "Sessions", "Live", "Drive",
    ] {
        assert!(screen.contains(&format!(" {name} ")), "{name}:\n{screen}");
    }
}

#[test]
fn the_current_tab_is_the_one_highlighted() {
    let f = ledger();
    let mut app = opened(&f, '4', "MIS-0002");
    press_all(&mut app, typed_tabs(3));
    let terminal = render(&app, 170, 40, true);
    let buffer = terminal.backend().buffer();
    // The text of the cells that have the selection's background, in the strip.
    let marked: String = (0..buffer.area.height)
        .flat_map(|y| (0..buffer.area.width).map(move |x| (x, y)))
        .filter(|(x, y)| {
            buffer[(*x, *y)].bg == ratatui::style::Color::Indexed(237) && *y == 8 && *x > 4
        })
        .map(|(x, y)| buffer[(x, y)].symbol().to_owned())
        .collect();
    assert_eq!(marked.trim(), "Sessions", "{marked:?}");
}

#[test]
fn enter_on_a_session_of_the_sessions_tab_opens_its_ticket_and_esc_goes_back_twice() {
    let f = ledger();
    let mut app = opened(&f, '4', "MIS-0002");
    press_all(&mut app, typed_tabs(3));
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
        (Kind::Mission, "MIS-0002", 3)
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
        // MIS-0002 is in review: Phases comes first, so Activity is the third tab.
        press_all(&mut app, typed_tabs(if id == "MIS-0002" { 2 } else { 1 }));
        let screen = screen_of(&render(&app, 170, 50, false));
        let lines: Vec<&str> = screen.lines().collect();
        // Newest first: the last event of `log` is the first one shown.
        let mut after = 0;
        for event in events.iter().rev() {
            // event <id> <name> <time> <head> <actor>
            let [_, event_id, _, time, head, _] = event.as_slice() else {
                panic!("{event:?}");
            };
            assert_eq!(event_id, id);
            // The sentences are checked in `ticket_facts_tests`: here, the time and the
            // 7-character commit of each event, newest first.
            let head = &head[..7];
            let found = lines
                .iter()
                .enumerate()
                .skip(after)
                .find(|(_, line)| {
                    let mut from = 0;
                    [time.as_str(), head].iter().all(|word| {
                        line.get(from..)
                            .and_then(|rest| rest.find(word))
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
    // Phases is first for a mission in review: one Tab to the Overview.
    other.here(|| press_all(&mut app, typed_tabs(1)));
    let screen = screen_of(&render(&app, 170, 40, false));
    assert!(
        screen.contains("Show it.") && screen.contains("☑ a milestone"),
        "{screen}"
    );
    // And again with a new reading, still from the repository of the snapshot.
    let again = read(&f.store, f.now).expect("reads");
    other.here(|| app.refresh(again));
    // The refresh keeps the Overview, which has the same name in the new tab list.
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
    // `ledger()` gives MIS-0004 the session of a cleaned drive: the seeded store has none.
    let f = super::tests::seeded();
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
        format!("started {}", crate::time::readable(facts.started_at)),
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
    // Gathers is the second tab (MIS-0121): the missions are the third.
    press_all(&mut app, vec![key(KeyCode::Tab), key(KeyCode::Tab)]);
    assert_eq!(app.tickets.last().expect("a ticket").tab, 2);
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
    without_time(screen.lines().last().unwrap_or_default())
}

/// `row` with the time an act was written left out.
fn without_time(row: &str) -> String {
    row.split_whitespace()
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
        ("done", '4', "MIS-0007", typed("v")),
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
        // The panel of the result, titled with the command the confirmation showed.
        let command = asked_page
            .split(" [y] run")
            .next()
            .unwrap_or_default()
            .to_owned();
        let confirmed = |f: &Fixture, mut keys: Vec<KeyEvent>| {
            keys.push(k('y'));
            let screen = play(f, keys);
            let rows = super::act_tests::panel_of(&screen, &command)
                .unwrap_or_else(|| panic!("{name}: no panel titled {command}:\n{screen}"));
            rows.iter().map(|row| without_time(row)).collect::<Vec<_>>()
        };
        let line_page = confirmed(&from_page, page_keys);
        let line_ticket = confirmed(&from_ticket, ticket_keys);
        assert!(!line_page.is_empty(), "{name}");
        assert_eq!(line_ticket, line_page, "{name}: the panel of the result");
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
            ('4', "MIS-0005", "vx"),
            ('4', "MIS-0003", "uax"),
            ('4', "MIS-0007", "vx"),
            ('4', "MIS-0008", "hx"),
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
            ('3', "Active initiative", "vx"),
            ('7', "a live debt", ""),
            ('7', "a live alert", "v"),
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
            open_into(&f, &mut app, digit, row);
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

// Milestone 3: the drive, decision, question and note tickets.

fn human() -> minifactory_model::Role {
    crate::drive::role_of(crate::actor::Actor::Human)
}

/// Writes `files` (path, text) into a new folder.
fn folder_of(files: &[(&str, &str)]) -> tempfile::TempDir {
    let folder = tempfile::tempdir().expect("folder");
    for (path, text) in files {
        let at = folder.path().join(path);
        std::fs::create_dir_all(at.parent().expect("a parent")).expect("dirs");
        std::fs::write(at, text).expect("file");
    }
    folder
}

/// A drive of the project, with a free layout, that Coder and Fixer write.
fn project_drive(f: &Fixture, name: &str) -> minifactory_model::DriveId {
    use minifactory_model::{Drive, DriveId, Layout, Role, Scope};
    let id = f.store.allocate::<DriveId>(human()).expect("id");
    let mut drive = Drive::new(id, name, Scope::Project, Layout::Free);
    drive.writers = vec![Role::Coder, Role::Fixer];
    f.store
        .append::<Drive>(
            id,
            None,
            &minifactory_store::Record::Created(drive),
            human(),
        )
        .expect("drive");
    id
}

/// Saves `files` as `role`, after the save at `after`, and gives the head of the new one.
fn save(
    f: &Fixture,
    drive: minifactory_model::DriveId,
    files: &[(&str, &str)],
    role: minifactory_model::Role,
    after: Option<minifactory_store::Head>,
    message: &str,
) -> minifactory_store::Head {
    let folder = folder_of(files);
    f.store
        .save_drive(drive, folder.path(), role, after, message)
        .expect("saved")
        .head
}

fn nested_drive(f: &Fixture) {
    let id = project_drive(f, "nested drive");
    save(
        f,
        id,
        &[
            ("a/b/c.txt", "text of c\nsecond line of c\n"),
            ("a/x.txt", "text of x\n"),
            ("d.txt", "text of d\n"),
            ("0.txt", "text of zero\n"),
        ],
        minifactory_model::Role::Coder,
        None,
        "first save",
    );
}

#[test]
fn the_drive_tree_shows_folders_first_closed_and_opens_with_enter_then_a_file_with_enter_and_esc_goes_back()
 {
    let f = ledger();
    nested_drive(&f);
    let mut app = opened(&f, '6', "nested drive");
    assert_eq!(app.tickets.last().expect("a ticket").kind, Kind::Drive);
    let tree = |app: &App| {
        let screen = screen_of(&render(app, 170, 40, false));
        // The names the tree shows, top to bottom, in the body of the Files tab.
        screen
            .lines()
            .filter_map(|line| {
                ["a/", "b/", "c.txt", "x.txt", "d.txt", "0.txt"]
                    .into_iter()
                    .find(|name| {
                        line.contains(&format!("▸ {name}"))
                            || line.contains(&format!("▾ {name}"))
                            || line.contains(&format!("▤ {name}"))
                    })
                    .map(str::to_owned)
            })
            .collect::<Vec<_>>()
    };
    // `a` first and closed, then the files by name.
    assert_eq!(tree(&app), ["a/", "0.txt", "d.txt"]);
    let screen = screen_of(&render(&app, 170, 40, false));
    assert!(screen.contains("▸ a/"), "{screen}");
    press_all(&mut app, vec![key(KeyCode::Enter)]);
    assert_eq!(tree(&app), ["a/", "b/", "x.txt", "0.txt", "d.txt"]);
    let screen = screen_of(&render(&app, 170, 40, false));
    assert!(
        screen.contains("▾ a/") && screen.contains("▸ b/"),
        "{screen}"
    );
    // Down to `b` and open it, down to `c.txt`, and Enter shows its text.
    press_all(&mut app, vec![key(KeyCode::Down), key(KeyCode::Enter)]);
    assert_eq!(tree(&app), ["a/", "b/", "c.txt", "x.txt", "0.txt", "d.txt"]);
    press_all(&mut app, vec![key(KeyCode::Down), key(KeyCode::Enter)]);
    let screen = screen_of(&render(&app, 170, 40, false));
    assert!(
        screen.contains("text of c") && screen.contains("second line of c"),
        "{screen}"
    );
    assert!(
        !screen.contains("▸ b/") && !screen.contains("▾ b/"),
        "the tree is hidden:\n{screen}"
    );
    // Esc goes back to the tree, as it was left; Esc again closes the ticket.
    press_all(&mut app, vec![key(KeyCode::Esc)]);
    assert_eq!(app.tickets.len(), 1);
    assert_eq!(tree(&app), ["a/", "b/", "c.txt", "x.txt", "0.txt", "d.txt"]);
    press_all(&mut app, vec![key(KeyCode::Esc)]);
    assert!(app.tickets.is_empty());
    // Enter on an open folder closes it; Left closes it too, Right opens it.
    let mut app = opened(&f, '6', "nested drive");
    press_all(&mut app, vec![key(KeyCode::Enter), key(KeyCode::Enter)]);
    assert_eq!(tree(&app), ["a/", "0.txt", "d.txt"]);
    press_all(&mut app, vec![key(KeyCode::Right)]);
    assert_eq!(tree(&app), ["a/", "b/", "x.txt", "0.txt", "d.txt"]);
    press_all(&mut app, vec![key(KeyCode::Left)]);
    assert_eq!(tree(&app), ["a/", "0.txt", "d.txt"]);
}

#[test]
fn a_long_file_of_a_drive_scrolls() {
    let f = ledger();
    let id = project_drive(&f, "long drive");
    let text: String = (1..=80).map(|n| format!("alpha {n:02}\n")).collect();
    save(
        &f,
        id,
        &[("long.txt", &text)],
        minifactory_model::Role::Coder,
        None,
        "long",
    );
    let mut app = opened(&f, '6', "long drive");
    press_all(&mut app, vec![key(KeyCode::Enter)]);
    let screen = screen_of(&render(&app, 170, 40, false));
    assert!(
        screen.contains("alpha 01") && !screen.contains("alpha 80"),
        "{screen}"
    );
    press_all(
        &mut app,
        std::iter::repeat_n(key(KeyCode::Down), 60).collect(),
    );
    let screen = screen_of(&render(&app, 170, 40, false));
    assert!(
        screen.contains("alpha 80") && !screen.contains("alpha 01"),
        "{screen}"
    );
    assert_eq!(app.tickets.len(), 1);
}

#[test]
fn the_ticket_of_a_drive_reads_its_last_save_and_writes_nothing_nor_restores_it() {
    let f = ledger();
    nested_drive(&f);
    let before = super::screen_tests::refs(&f);
    let mut app = opened(&f, '6', "nested drive");
    press_all(&mut app, vec![key(KeyCode::Enter), key(KeyCode::Tab)]);
    let _ = render(&app, 170, 40, false);
    app.refresh(read(&f.store, f.now).expect("reads"));
    assert_eq!(super::screen_tests::refs(&f), before);
    // No folder of the drive was made on disk.
    let id = ids_of(&read(&f.store, f.now).expect("reads"), f.now, '6')
        .into_iter()
        .find(|(_, name)| name == "nested drive")
        .expect("the drive")
        .0;
    let folder = crate::drive::folder(&f.store, id.parse().expect("id")).expect("a path");
    assert!(!folder.exists(), "{}", folder.display());
}

#[test]
fn the_history_tab_lists_each_save_with_its_commit_the_role_its_moment_and_its_message() {
    let f = ledger();
    let id = project_drive(&f, "saved twice");
    let first = save(
        &f,
        id,
        &[("one.txt", "1\n")],
        minifactory_model::Role::Coder,
        None,
        "first save",
    );
    let second = save(
        &f,
        id,
        &[("one.txt", "1\n"), ("two.txt", "2\n")],
        minifactory_model::Role::Fixer,
        Some(first),
        "second save",
    );
    let mut app = opened(&f, '6', "saved twice");
    press_all(&mut app, vec![key(KeyCode::Tab)]);
    assert_eq!(app.tickets.last().expect("a ticket").tab_name(), "History");
    let screen = screen_of(&render(&app, 170, 40, false));
    let rows: Vec<&str> = screen.lines().collect();
    let row_of = |head: &minifactory_store::Head, role: &str, message: &str| {
        let short: String = head.to_string().chars().take(7).collect();
        rows.iter()
            .position(|line| {
                let at = |word: &str| line.find(word);
                matches!((at(&short), at(role), at(message)), (Some(a), Some(b), Some(c)) if a < b && b < c)
            })
            .unwrap_or_else(|| panic!("{short} {role} {message}:\n{screen}"))
    };
    // Newest first.
    let newest = row_of(&second, "fixer", "second save");
    let oldest = row_of(&first, "coder", "first save");
    assert!(newest < oldest, "{screen}");
    let history = f.store.drive_history(id).expect("history");
    for save in &history {
        assert!(screen.contains(&crate::time::utc(save.at)), "{screen}");
    }
}

#[test]
fn an_empty_drive_and_a_drive_never_saved_say_so() {
    let f = ledger();
    // The ledger's session drive is never saved.
    let mut app = opened(&f, '6', "session drive");
    let screen = screen_of(&render(&app, 170, 40, false));
    assert!(screen.contains("Empty drive."), "{screen}");
    press_all(&mut app, vec![key(KeyCode::Tab)]);
    let screen = screen_of(&render(&app, 170, 40, false));
    assert!(screen.contains("never saved"), "{screen}");
    // A drive saved with nothing in it is empty too.
    let id = project_drive(&f, "saved empty");
    save(&f, id, &[], minifactory_model::Role::Coder, None, "nothing");
    let app = opened(&f, '6', "saved empty");
    let screen = screen_of(&render(&app, 170, 40, false));
    assert!(screen.contains("Empty drive."), "{screen}");
}

/// Runs `git args` in the repository of `f` with `input` on its standard input, and gives
/// what it printed.
fn git_input(f: &Fixture, args: &[&str], input: &[u8]) -> String {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let mut child = Command::new("git")
        .args(args)
        .current_dir(f.path())
        // `commit-tree` needs an identity, which a CI runner has not configured.
        .env("GIT_AUTHOR_NAME", "test")
        .env("GIT_AUTHOR_EMAIL", "test@example.com")
        .env("GIT_COMMITTER_NAME", "test")
        .env("GIT_COMMITTER_EMAIL", "test@example.com")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("git runs");
    child
        .stdin
        .take()
        .expect("a pipe")
        .write_all(input)
        .expect("written");
    let output = child.wait_with_output().expect("git ends");
    assert!(output.status.success(), "git {args:?}");
    String::from_utf8(output.stdout)
        .expect("utf8")
        .trim()
        .to_owned()
}

/// The drive `id` with the `Cleaned` event on its ref and its content ref still there.
fn write_cleaned(f: &Fixture, id: minifactory_model::DriveId) {
    use minifactory_model::{Drive, DriveEvent, Snapshot as _};
    let entry = f.store.read::<Drive>(id).expect("reads").expect("exists");
    let event = DriveEvent::Cleaned { at: f.now };
    let after = entry.snapshot.apply(&event).expect("cleaned");
    let record = minifactory_store::Record::<Drive, DriveEvent>::Event(event);
    let event_blob = git_input(
        f,
        &["hash-object", "-w", "--stdin"],
        serde_json::to_string(&record).expect("json").as_bytes(),
    );
    let state_blob = git_input(
        f,
        &["hash-object", "-w", "--stdin"],
        serde_json::to_string(&after).expect("json").as_bytes(),
    );
    let listing =
        format!("100644 blob {event_blob}\tevent.json\n100644 blob {state_blob}\tstate.json\n");
    let tree = git_input(f, &["mktree"], listing.as_bytes());
    let parent = entry.head.to_string();
    let commit = git_input(
        f,
        &[
            "commit-tree",
            &tree,
            "-m",
            "written by a test",
            "-p",
            &parent,
        ],
        b"",
    );
    git_input(
        f,
        &[
            "update-ref",
            &format!("refs/minifactory/drives/{id}"),
            &commit,
        ],
        b"",
    );
}

#[test]
fn a_cleaned_drive_says_it_was_cleaned_and_its_history_still_lists_its_saves() {
    let f = ledger();
    let id = project_drive(&f, "cleaned elsewhere");
    save(
        &f,
        id,
        &[("kept.txt", "kept\n")],
        minifactory_model::Role::Coder,
        None,
        "the only save",
    );
    // Another clone cleaned it: the event is here, and the content ref is until a sync
    // deletes it (DEC-0014). The store's own `append` refuses `Cleaned`, so the history is
    // written with git, as a clone that fetched it holds it.
    write_cleaned(&f, id);
    let mut app = opened(&f, '6', "cleaned elsewhere");
    let screen = screen_of(&render(&app, 170, 40, false));
    assert!(screen.contains("cleaned"), "{screen}");
    assert!(
        !screen.contains("kept.txt"),
        "no content is shown:\n{screen}"
    );
    press_all(&mut app, vec![key(KeyCode::Tab)]);
    let screen = screen_of(&render(&app, 170, 40, false));
    assert!(
        screen.contains("the only save") && screen.contains("coder"),
        "{screen}"
    );
}

#[test]
fn a_drive_cleaned_with_drive_clean_says_so_and_has_no_save_left_to_list() {
    use minifactory_model::{Drive, DriveId, InitiativeId, Role};
    let f = ledger();
    // The drive of the finished INI-0003, saved and then cleaned as `drive clean` does it:
    // the content ref is deleted with its saves (DEC-0014).
    let id = f.store.allocate::<DriveId>(human()).expect("id");
    let mut drive = Drive::for_initiative(id, InitiativeId::new(3));
    drive.writers.push(Role::Coder);
    f.store
        .append::<Drive>(
            id,
            None,
            &minifactory_store::Record::Created(drive),
            human(),
        )
        .expect("drive");
    save(&f, id, &[("gone.txt", "gone\n")], Role::Coder, None, "lost");
    f.store
        .clean_drive(id, f.now, None, human())
        .expect("cleaned");
    let mut app = opened(&f, '6', &id.to_string());
    let screen = screen_of(&render(&app, 170, 40, false));
    assert!(screen.contains("was cleaned"), "{screen}");
    assert!(!screen.contains("gone.txt"), "{screen}");
    press_all(&mut app, vec![key(KeyCode::Tab)]);
    let screen = screen_of(&render(&app, 170, 40, false));
    assert!(screen.contains("No save is kept"), "{screen}");
}

/// A mission with its own drive, saved with `files`.
fn mission_with_drive(f: &Fixture, files: &[(&str, &str)]) -> minifactory_model::MissionId {
    use minifactory_model::{Drive, DriveId, Mission, MissionId};
    let mission = f.store.allocate::<MissionId>(human()).expect("id");
    let drive = f.store.allocate::<DriveId>(human()).expect("id");
    let mut definition = Mission::new(mission, "With a drive").with_body("Body.\n");
    definition.drive = Some(drive);
    f.store
        .create_mission_with_drive(&definition, &Drive::for_mission(drive, mission), human())
        .expect("created");
    if !files.is_empty() {
        save(
            f,
            drive,
            files,
            minifactory_model::Role::Coder,
            None,
            "milestone notes",
        );
    }
    mission
}

#[test]
fn the_mission_drive_tab_browses_the_drive_and_esc_goes_from_a_file_to_the_tree_then_the_page() {
    let f = ledger();
    let mission = mission_with_drive(
        &f,
        &[
            ("milestones/MIL-0001/notes.md", "the notes\n"),
            ("findings/f.md", "a finding\n"),
        ],
    );
    let mut app = opened(&f, '4', &mission.to_string());
    press_all(&mut app, typed_tabs(4));
    assert_eq!(app.tickets.last().expect("a ticket").tab_name(), "Drive");
    let screen = screen_of(&render(&app, 170, 40, false));
    assert!(
        screen.contains("▸ findings/") && screen.contains("▸ milestones/"),
        "{screen}"
    );
    // findings/ then milestones/: open the second, then its folder, then the file.
    press_all(
        &mut app,
        vec![
            key(KeyCode::Down),
            key(KeyCode::Enter),
            key(KeyCode::Down),
            key(KeyCode::Enter),
            key(KeyCode::Down),
            key(KeyCode::Enter),
        ],
    );
    let screen = screen_of(&render(&app, 170, 40, false));
    assert!(screen.contains("the notes"), "{screen}");
    press_all(&mut app, vec![key(KeyCode::Esc)]);
    assert_eq!(app.tickets.len(), 1);
    let screen = screen_of(&render(&app, 170, 40, false));
    assert!(
        screen.contains("notes.md") && !screen.contains("the notes"),
        "{screen}"
    );
    press_all(&mut app, vec![key(KeyCode::Esc)]);
    assert!(app.tickets.is_empty());
}

#[test]
fn the_mission_drive_tab_says_so_without_a_drive_and_with_an_empty_one() {
    let f = ledger();
    // The seeded missions predate drives.
    let mut app = opened(&f, '4', "MIS-0002");
    // MIS-0002 is in review: Phases is first, so Drive is the sixth tab.
    press_all(&mut app, typed_tabs(5));
    let screen = screen_of(&render(&app, 170, 40, false));
    assert!(screen.contains("This mission has no drive."), "{screen}");
    let mission = mission_with_drive(&f, &[]);
    let mut app = opened(&f, '4', &mission.to_string());
    press_all(&mut app, typed_tabs(4));
    let screen = screen_of(&render(&app, 170, 40, false));
    assert!(screen.contains("Empty drive."), "{screen}");
}

fn decision_with_text(f: &Fixture, title: &str, text: &str) -> minifactory_model::DecisionId {
    use minifactory_model::{Decision, DecisionId};
    let id = f.store.allocate::<DecisionId>(human()).expect("id");
    f.store
        .append::<Decision>(
            id,
            None,
            &minifactory_store::Record::Created(Decision::new(id, title).with_body(text)),
            human(),
        )
        .expect("decision");
    id
}

#[test]
fn a_decision_ticket_shows_its_text_and_the_acts_of_a_proposed_one() {
    let f = ledger();
    let id = decision_with_text(
        &f,
        "With a text",
        "The reasoning of the decision.\n\nSecond paragraph.",
    );
    let mut app = opened(&f, '8', &id.to_string());
    let screen = screen_of(&render(&app, 170, 40, false));
    assert!(
        screen.contains("The reasoning of the decision."),
        "{screen}"
    );
    assert!(screen.contains("Second paragraph."), "{screen}");
    assert!(screen.contains("proposed"), "{screen}");
    // It is proposed: accept and reject are bound on its ticket.
    assert!(app.keys().contains(&('v', "accept")) && app.keys().contains(&('x', "reject")));
    press_all(&mut app, typed("v"));
    assert!(matches!(app.mode, super::app::Mode::Confirm(_)));
    // The four states are all shown with their title; a decision with no text says so.
    for title in [
        "Proposed one",
        "Accepted one",
        "Rejected one",
        "Superseded one",
    ] {
        let app = opened(&f, '8', title);
        let screen = screen_of(&render(&app, 170, 40, false));
        assert!(
            screen.contains(title) && screen.contains("No text."),
            "{title}:\n{screen}"
        );
    }
}

#[test]
fn an_open_question_ticket_shows_the_question_the_proposals_and_the_answer_line() {
    let f = ledger();
    let mut app = opened(&f, '9', "Which grammar?");
    let screen = screen_of(&render(&app, 170, 40, false));
    assert!(
        screen.contains("Which grammar?") && screen.contains("A body line."),
        "{screen}"
    );
    // The agent's proposals, numbered as the digits of the answer line use them.
    assert!(
        screen.contains("1  yes") && screen.contains("2  no"),
        "{screen}"
    );
    assert!(
        screen.contains("Answer QST-0002"),
        "the answer line:\n{screen}"
    );
    assert!(screen.contains("blocking"), "{screen}");
    // `a` opens the line, and what is typed is in it.
    press_all(&mut app, typed("a"));
    press_all(&mut app, typed("my answer"));
    let screen = screen_of(&render(&app, 170, 40, false));
    assert!(
        screen
            .lines()
            .any(|line| line.contains("my answer") && line.contains('▏')),
        "{screen}"
    );
}

#[test]
fn an_answered_question_ticket_shows_the_answer_and_no_answer_line() {
    let f = ledger();
    let app = opened(&f, '9', "Which format?");
    let screen = screen_of(&render(&app, 170, 40, false));
    assert!(screen.contains("Which format?"), "{screen}");
    assert!(
        !screen.contains("Answer QST-"),
        "no line to answer:\n{screen}"
    );
    let rows: Vec<&str> = screen.lines().collect();
    let heading = rows
        .iter()
        .position(|line| line.contains("Answer"))
        .unwrap_or_else(|| panic!("an Answer heading:\n{screen}"));
    assert!(rows[heading + 1].contains("yes"), "{screen}");
    assert!(app.keys().is_empty() || !app.keys().iter().any(|(key, _)| *key == 'a'));
}

fn note_with(
    f: &Fixture,
    kind: crate::cli::NoteType,
    title: &str,
    body: &str,
    links: &[&str],
) -> String {
    use crate::cli::{NoteType, NoteWrite};
    let args = NoteWrite {
        kind,
        title: title.to_owned(),
        body: Some(body.to_owned()),
        scope: "project".to_owned(),
        links: links.iter().map(|link| (*link).to_owned()).collect(),
        priority: (kind == NoteType::Debt).then(|| "high".to_owned()),
        effort: matches!(kind, NoteType::Debt | NoteType::Defect).then(|| "M".to_owned()),
        severity: matches!(kind, NoteType::Defect | NoteType::Risk).then(|| "critical".to_owned()),
        evidence: (kind == NoteType::Defect).then(|| "reproduced".to_owned()),
        actor: matches!(kind, NoteType::Defect | NoteType::Risk).then(|| "normal use".to_owned()),
        level: (kind == NoteType::Alert).then(|| "critical".to_owned()),
    };
    f.here(|| crate::note::write(&args))
        .unwrap_or_else(|err| panic!("{title}: {err:#}"))
        .text()
        .split_whitespace()
        .nth(1)
        .expect("an identifier")
        .to_owned()
}

#[test]
fn a_note_ticket_shows_its_title_body_and_type_properties_for_each_of_the_six_types() {
    use crate::cli::NoteType;
    let f = ledger();
    // (type, the properties its card shows)
    let cases = [
        (NoteType::Debt, vec!["priority high", "effort M"]),
        (
            NoteType::Defect,
            vec![
                "severity critical",
                "effort M",
                "evidence reproduced",
                "actor normal use",
            ],
        ),
        (
            NoteType::Risk,
            vec!["severity critical", "actor normal use"],
        ),
        (NoteType::Note, vec![]),
        (NoteType::Trap, vec![]),
        (NoteType::Alert, vec!["level critical"]),
    ];
    for (kind, properties) in cases {
        let title = format!("ticket of a {kind:?}");
        let links: &[&str] = if kind == NoteType::Alert {
            &["MIS-0001"]
        } else {
            &[]
        };
        let id = note_with(
            &f,
            kind,
            &title,
            "The body of the note.\nSecond line.",
            links,
        );
        let app = opened(&f, '7', &id);
        let top = app.tickets.last().expect("a ticket");
        assert_eq!((top.kind, top.id.as_str()), (Kind::Note, id.as_str()));
        let screen = screen_of(&render(&app, 170, 40, false));
        assert!(screen.contains(&title), "{kind:?}:\n{screen}");
        assert!(
            screen.contains("The body of the note.") && screen.contains("Second line."),
            "{kind:?}:\n{screen}"
        );
        for property in properties {
            assert!(screen.contains(property), "{kind:?}: {property}\n{screen}");
        }
        // The type and the status are in the properties card, in words.
        assert!(
            screen.contains(&format!("{kind:?}").to_lowercase()),
            "{kind:?}:\n{screen}"
        );
    }
}

#[test]
fn a_link_of_a_note_opens_the_ticket_of_the_record_it_names() {
    use crate::cli::NoteType;
    let f = ledger();
    let id = note_with(
        &f,
        NoteType::Alert,
        "an alert with links",
        "Look.",
        &["MIS-0001", "DEC-0001"],
    );
    let mut app = opened(&f, '7', &id);
    let screen = screen_of(&render(&app, 170, 40, false));
    assert!(
        screen.contains("MIS-0001  Running one") && screen.contains("DEC-0001  Proposed one"),
        "{screen}"
    );
    press_all(&mut app, vec![key(KeyCode::Enter)]);
    assert_eq!(app.tickets.len(), 2);
    assert_eq!(app.tickets.last().expect("a ticket").id, "MIS-0001");
    press_all(
        &mut app,
        vec![key(KeyCode::Esc), key(KeyCode::Down), key(KeyCode::Enter)],
    );
    let top = app.tickets.last().expect("a ticket");
    assert_eq!((top.kind, top.id.as_str()), (Kind::Decision, "DEC-0001"));
    press_all(&mut app, vec![key(KeyCode::Esc), key(KeyCode::Esc)]);
    assert!(app.tickets.is_empty());
}

#[test]
fn the_checklists_drive_with_a_b_c_and_d_shows_a_closed_first_then_b_then_the_text_of_c() {
    let f = ledger();
    let id = project_drive(&f, "two files");
    save(
        &f,
        id,
        &[
            ("a/b/c.txt", "the text of c\n"),
            ("d.txt", "the text of d\n"),
        ],
        minifactory_model::Role::Coder,
        None,
        "the save",
    );
    let mut app = opened(&f, '6', "two files");
    let screen = screen_of(&render(&app, 170, 40, false));
    let at = |screen: &str, word: &str| screen.lines().position(|line| line.contains(word));
    assert!(at(&screen, "▸ a/") < at(&screen, "▤ d.txt"), "{screen}");
    assert!(
        at(&screen, "▸ a/").is_some() && !screen.contains("b/"),
        "{screen}"
    );
    press_all(&mut app, vec![key(KeyCode::Enter)]);
    let screen = screen_of(&render(&app, 170, 40, false));
    assert!(at(&screen, "▾ a/") < at(&screen, "▸ b/"), "{screen}");
    press_all(
        &mut app,
        vec![key(KeyCode::Down), key(KeyCode::Enter), key(KeyCode::Down)],
    );
    press_all(&mut app, vec![key(KeyCode::Enter)]);
    let screen = screen_of(&render(&app, 170, 40, false));
    assert!(screen.contains("the text of c"), "{screen}");
    press_all(&mut app, vec![key(KeyCode::Esc)]);
    let screen = screen_of(&render(&app, 170, 40, false));
    assert!(
        screen.contains("▤ c.txt") && !screen.contains("the text of c"),
        "{screen}"
    );
    press_all(&mut app, vec![key(KeyCode::Esc)]);
    assert!(app.tickets.is_empty());
}

#[test]
fn every_kind_of_ticket_draws_its_title_and_its_tabs_at_80_by_24() {
    let f = ledger();
    let cases = [
        ('4', "MIS-0001", "○ Running one"),
        ('5', "SES-0001", "◍ Coder of Running one"),
        ('6', "project drive", "▣ project drive"),
        ('8', "Proposed one", "◇ Proposed one"),
        ('9', "Which grammar?", "◆ Which grammar?"),
        ('3', "Active initiative", "◍ Active initiative"),
        ('7', "a live debt", "✎ a live debt"),
    ];
    for (digit, needle, title) in cases {
        let app = opened(&f, digit, needle);
        let screen = screen_of(&render(&app, 80, 24, false));
        assert!(screen.contains(title), "{needle}:\n{screen}");
        let top = app.tickets.last().expect("a ticket");
        if top.tabs().len() > 1 {
            for name in top.tabs() {
                assert!(
                    screen.contains(&format!(" {name} ")),
                    "{needle}: {name}\n{screen}"
                );
            }
        }
        assert!(screen.lines().count() <= 24, "{screen}");
    }
    // The body of the first tab of a mission fits, with its milestones: MIS-0002 is in
    // review, so its first tab is Phases and the Overview is one Tab on.
    let mut app = opened(&f, '4', "MIS-0002");
    press_all(&mut app, typed_tabs(1));
    let screen = screen_of(&render(&app, 80, 24, false));
    assert!(
        screen.contains("Done when") && screen.contains("☑ a milestone"),
        "{screen}"
    );
}

#[test]
fn a_mission_with_sessions_a_fix_round_and_an_open_question_shows_each_of_its_five_tabs() {
    use minifactory_model::{MissionId, Role, SessionEvent};
    let f = super::act_tests::acting();
    // MIS-0007 has its three rounds of fix; it gets a live session with a log, an ended
    // one and a question.
    let mission: MissionId = "MIS-0007".parse().expect("id");
    let now = f.now.as_unix_seconds();
    let live = f.session(
        mission,
        Role::Coder,
        "laptop",
        now - 40,
        &[SessionEvent::Heartbeat {
            at: Timestamp::from_unix_seconds(now - 5),
        }],
    );
    f.session(
        mission,
        Role::Reviewer,
        "desk",
        now - 400,
        &[SessionEvent::Ended {
            at: Timestamp::from_unix_seconds(now - 300),
            how: minifactory_model::Ending::Exited { code: 0 },
        }],
    );
    let asked = f.ask(mission, live, "Which way?");
    append(
        &crate::logs::path(f.store.common_dir(), live),
        "compiling\nall green\n",
    );
    let mut app = opened(&f, '4', "MIS-0007");
    let screens: Vec<String> = (0..5)
        .map(|tab| {
            if tab > 0 {
                press_all(&mut app, vec![key(KeyCode::Tab)]);
            }
            screen_of(&render(&app, 170, 50, false))
        })
        .collect();
    // Overview: the body, the milestone, the three rounds of fix.
    for word in [
        "Show it.",
        "☑ a milestone",
        "Fix round 1",
        "Fix round 3",
        "☑ finding 3",
    ] {
        assert!(screens[0].contains(word), "{word}:\n{}", screens[0]);
    }
    // Activity: the events, newest first, whatever else the mission has.
    assert!(screens[1].contains("created"), "{}", screens[1]);
    // Sessions: both, one under Running and one under Ended.
    let sessions = &screens[2];
    assert!(
        sessions.contains(&live.to_string()) && sessions.contains("reviewer"),
        "{sessions}"
    );
    // Live: the log of the running one.
    assert!(
        screens[3].contains("compiling") && screens[3].contains("all green"),
        "{}",
        screens[3]
    );
    // Drive: the mission has none.
    assert!(
        screens[4].contains("This mission has no drive."),
        "{}",
        screens[4]
    );
    // Back on any tab, `a` answers the open question.
    press_all(&mut app, typed("a"));
    let super::app::Mode::Typing(typing) = &app.mode else {
        panic!("{:?}", app.mode);
    };
    assert_eq!(typing.id, asked.to_string());
}

// MIS-0120 milestone 2: the Phases tab of a mission ticket.

const PHASES_FIRST: [&str; 6] = [
    "Phases", "Overview", "Activity", "Sessions", "Live", "Drive",
];
const PHASES_LAST: [&str; 6] = [
    "Overview", "Activity", "Sessions", "Live", "Drive", "Phases",
];

/// Tab until the ticket on top shows the tab called `name`.
fn to_tab(app: &mut App, name: &str) {
    for _ in 0..8 {
        if app.tickets.last().expect("a ticket").tab_name() == name {
            return;
        }
        press_all(app, vec![key(KeyCode::Tab)]);
    }
    panic!("no tab {name}");
}

/// The lines of `live::render` for `phases` after its two header lines, trimmed.
fn expected_rows(phases: Vec<crate::live::Phase>, tail: &[&str]) -> Vec<String> {
    let frame = crate::live::Frame {
        phases,
        tail: tail.iter().map(|line| (*line).to_owned()).collect(),
        ..crate::live::Frame::default()
    };
    crate::live::render(&frame, false, 200)
        .into_iter()
        .skip(2)
        .map(|line| line.trim().to_owned())
        .collect()
}

/// The index of the first row of `screen` that holds each of `rows`, which must follow
/// one another on consecutive rows.
fn consecutive_rows(screen: &str, rows: &[String]) {
    let lines: Vec<&str> = screen.lines().collect();
    let first = lines
        .iter()
        .position(|line| line.contains(rows[0].as_str()))
        .unwrap_or_else(|| panic!("{:?} is not on the screen:\n{screen}", rows[0]));
    for (at, row) in rows.iter().enumerate() {
        assert!(
            lines
                .get(first + at)
                .is_some_and(|line| line.contains(row.as_str())),
            "row {at} {row:?} after {:?}:\n{screen}",
            rows[0]
        );
    }
}

#[test]
fn the_tabs_of_a_mission_ticket_put_phases_first_while_running_or_in_review_and_last_otherwise() {
    use minifactory_model::MissionState;
    let f = super::pages_tests::every_state();
    let snapshot = read(&f.store, f.now).expect("reads");
    for state in MissionState::ALL {
        // The git store never reaches `checks` or `human`, which only the server writes.
        let Some(mission) = snapshot
            .missions
            .values()
            .find(|mission| mission.state == state)
        else {
            assert!(matches!(state, MissionState::Checks | MissionState::Human));
            continue;
        };
        let ticket =
            super::ticket::Ticket::open(&snapshot, &mission.mission.id.to_string()).expect("opens");
        let expected = match state {
            MissionState::Running
            | MissionState::Checks
            | MissionState::Review
            | MissionState::Human => PHASES_FIRST,
            MissionState::Draft
            | MissionState::Ready
            | MissionState::Done
            | MissionState::Problem
            | MissionState::Held
            | MissionState::Abandoned => PHASES_LAST,
        };
        assert_eq!(ticket.tabs(), expected, "{state:?}");
        assert_eq!(ticket.tab, 0, "{state:?}");
        assert_eq!(ticket.tab_name(), expected[0], "{state:?}");
    }
}

#[test]
fn a_ticket_opens_on_its_first_tab_phases_for_a_mission_in_review_overview_for_the_others() {
    let f = super::act_tests::acting();
    for (id, tab, word) in [
        ("MIS-0002", "Phases", "reviewer"),
        ("MIS-0001", "Overview", "Show it."),
        ("MIS-0007", "Overview", "Show it."),
    ] {
        let app = opened(&f, '4', id);
        assert_eq!(
            app.tickets.last().expect("a ticket").tab_name(),
            tab,
            "{id}"
        );
        let screen = screen_of(&render(&app, 170, 40, false));
        assert!(screen.contains(word), "{id}:\n{screen}");
        if tab == "Overview" {
            assert!(!screen.contains("SES-0002"), "{id}:\n{screen}");
        }
    }
}

#[test]
fn the_phase_rows_of_a_mission_in_review_are_the_lines_run_draws_for_the_same_sessions() {
    let f = ledger();
    let app = opened(&f, '4', "MIS-0002");
    let screen = screen_of(&render(&app, 170, 40, false));
    // The lost reviewer, the fixer that ended well, then what is still to come.
    let rows: Vec<String> = [
        "✗ reviewer  SES-0002  0s lost",
        "✓ fixer     SES-0003  1m40s",
        "○ reviewer",
        "○ checks",
        "○ merge",
    ]
    .map(str::to_owned)
    .to_vec();
    consecutive_rows(&screen, &rows);
    // And each is the line of `run`'s screen for the sessions of the mission.
    let snapshot = read(&f.store, f.now).expect("reads");
    let sessions: Vec<_> = snapshot
        .sessions
        .iter()
        .filter(|session| {
            session
                .mission
                .is_some_and(|id| id.to_string() == "MIS-0002")
        })
        .cloned()
        .collect();
    let frame = crate::live::with_pending(crate::live::Frame {
        phases: crate::live::phases(&sessions, false, f.now),
        ..crate::live::Frame::default()
    });
    let drawn = expected_rows(frame.phases, &[]);
    assert_eq!(drawn.len(), rows.len(), "{drawn:?}");
    for (row, line) in rows.iter().zip(&drawn) {
        assert_eq!(
            &row.split_whitespace().collect::<Vec<_>>(),
            &line.split_whitespace().collect::<Vec<_>>()
        );
    }
    consecutive_rows(&screen, &drawn);
}

/// A running mission of `every_state` with an ended coder and a live reviewer whose log
/// has five lines. Returns the fixture and the two sessions.
fn running_with_a_live_reviewer() -> (
    Fixture,
    minifactory_model::SessionId,
    minifactory_model::SessionId,
) {
    use minifactory_model::{Ending, Role, SessionEvent};
    let f = super::pages_tests::every_state();
    let mission: minifactory_model::MissionId = "MIS-0009".parse().expect("id");
    let now = f.now.as_unix_seconds();
    let coder = f.session(
        mission,
        Role::Coder,
        "laptop",
        now - 300,
        &[SessionEvent::Ended {
            at: Timestamp::from_unix_seconds(now - 200),
            how: Ending::Exited { code: 0 },
        }],
    );
    let reviewer = f.session(
        mission,
        Role::Reviewer,
        "laptop",
        now - 40,
        &[SessionEvent::Heartbeat {
            at: Timestamp::from_unix_seconds(now - 5),
        }],
    );
    append(
        &log_file(&f, &reviewer.to_string()),
        "tail-1\ntail-2\ntail-3\ntail-4\ntail-5\n",
    );
    (f, coder, reviewer)
}

#[test]
fn a_running_mission_shows_its_running_phase_with_the_last_lines_of_its_log() {
    let (f, coder, reviewer) = running_with_a_live_reviewer();
    let app = opened(&f, '4', "MIS-0009");
    assert_eq!(app.tickets.last().expect("a ticket").tab_name(), "Phases");
    let screen = screen_of(&render(&app, 170, 40, false));
    let rows = [
        format!("✓ coder     {coder}  1m40s"),
        format!("● reviewer  {reviewer}  0:40 running"),
        "tail-3".to_owned(),
        "tail-4".to_owned(),
        "tail-5".to_owned(),
        "○ checks".to_owned(),
        "○ merge".to_owned(),
    ];
    consecutive_rows(&screen, &rows);
    assert!(!screen.contains("tail-2"), "{screen}");
}

#[test]
fn a_merged_done_mission_ends_with_its_merge_and_shows_nothing_to_come() {
    let f = ledger();
    // MIS-0004 is done and its branch is merged; it has the session of a cleaned drive.
    let mut app = opened(&f, '4', "MIS-0004");
    to_tab(&mut app, "Phases");
    let screen = screen_of(&render(&app, 170, 40, false));
    assert!(screen.contains("✓ coder"), "{screen}");
    assert!(screen.contains("✓ merge"), "{screen}");
    for pending in ["○ reviewer", "○ checks", "○ merge"] {
        assert!(!screen.contains(pending), "{pending}:\n{screen}");
    }
}

#[test]
fn a_held_mission_shows_its_past_phases_and_no_phase_to_come() {
    use minifactory_model::{Ending, Role, SessionEvent};
    let f = ledger();
    let held: minifactory_model::MissionId = "MIS-0003".parse().expect("id");
    let now = f.now.as_unix_seconds();
    f.session(
        held,
        Role::Coder,
        "laptop",
        now - 300,
        &[SessionEvent::Ended {
            at: Timestamp::from_unix_seconds(now - 200),
            how: Ending::Exited { code: 0 },
        }],
    );
    let mut app = opened(&f, '4', "MIS-0003");
    to_tab(&mut app, "Phases");
    let screen = screen_of(&render(&app, 170, 40, false));
    assert!(screen.contains("✓ coder"), "{screen}");
    for pending in ["○ reviewer", "○ checks", "○ merge"] {
        assert!(!screen.contains(pending), "{pending}:\n{screen}");
    }
}

#[test]
fn a_draft_with_no_session_has_no_phase_yet() {
    let f = ledger();
    let mut app = opened(&f, '4', "MIS-0005");
    to_tab(&mut app, "Phases");
    let screen = screen_of(&render(&app, 170, 40, false));
    assert!(screen.contains("No phase yet."), "{screen}");
}

#[test]
fn the_glyphs_of_the_phases_take_the_tones_of_the_theme() {
    let (f, _, _) = running_with_a_live_reviewer();
    let app = opened(&f, '4', "MIS-0009");
    let terminal = render(&app, 170, 40, true);
    let buffer = terminal.backend().buffer();
    let colour_of = |glyph: &str| {
        buffer
            .content()
            .iter()
            .find(|cell| cell.symbol() == glyph)
            .map(|cell| cell.style().fg)
            .unwrap_or_else(|| panic!("no {glyph} drawn"))
    };
    let (done, running, pending) = (colour_of("✓"), colour_of("●"), colour_of("○"));
    assert!(done.is_some() && running.is_some() && pending.is_some());
    assert_ne!(done, running);
    assert_ne!(running, pending);
    assert_ne!(done, pending);
    // The tail is dim, as the pending phases are.
    let tail = buffer
        .content()
        .iter()
        .find(|cell| cell.symbol() == "t")
        .map(|cell| cell.style().fg);
    assert!(tail.is_some());
}

#[test]
fn up_and_down_scroll_the_phases_as_text() {
    use minifactory_model::{Ending, Role, SessionEvent};
    let f = super::pages_tests::every_state();
    let mission: minifactory_model::MissionId = "MIS-0009".parse().expect("id");
    let now = f.now.as_unix_seconds();
    let mut ids = Vec::new();
    for n in 0..12u64 {
        let id = f.session(
            mission,
            Role::Coder,
            "laptop",
            now - 1000 + n * 10,
            &[SessionEvent::Ended {
                at: Timestamp::from_unix_seconds(now - 1000 + n * 10 + 5),
                how: Ending::Exited { code: 0 },
            }],
        );
        ids.push(id.to_string());
    }
    let mut app = opened(&f, '4', "MIS-0009");
    let top = app.tickets.last().expect("a ticket");
    assert_eq!(top.tab_name(), "Phases");
    assert!(!top.selects() && !top.is_log());
    let before = screen_of(&render(&app, 120, 20, false));
    // The first rows fit, the last do not; two Downs move the text up by two rows.
    assert!(
        before.contains(&ids[0]) && !before.contains(&ids[11]),
        "{before}"
    );
    press_all(&mut app, vec![key(KeyCode::Down), key(KeyCode::Down)]);
    let after = screen_of(&render(&app, 120, 20, false));
    assert!(
        !after.contains(&ids[0]) && !after.contains(&ids[1]),
        "{after}"
    );
    assert!(after.contains(&ids[2]), "{after}");
    press_all(&mut app, vec![key(KeyCode::Up), key(KeyCode::Up)]);
    assert_eq!(screen_of(&render(&app, 120, 20, false)), before);
}

#[test]
fn when_the_state_of_the_mission_changes_the_ticket_stays_on_the_tab_of_the_same_name() {
    let f = ledger();
    let mut app = opened(&f, '4', "MIS-0002");
    to_tab(&mut app, "Live");
    assert_eq!(app.tickets.last().expect("a ticket").tab, 4);
    // The reviewer finds it valid: the mission is done, and Phases moves to the end.
    f.declare(
        "MIS-0002".parse().expect("id"),
        vec![minifactory_model::Declaration::Valid],
    );
    app.refresh(read(&f.store, f.now).expect("reads"));
    let top = app.tickets.last().expect("a ticket");
    assert_eq!(top.tabs(), PHASES_LAST);
    assert_eq!((top.tab_name(), top.tab), ("Live", 3));
    let screen = screen_of(&render(&app, 170, 40, false));
    // The stale reviewer still counts as live on the Live tab, as it always did.
    assert!(screen.contains("SES-0002"), "{screen}");
}

// MIS-0120 milestone 3: the Live tab keeps the last log after its session ends.

/// `seeded()`: MIS-0006 is ready and has no session.
fn session_of_mis_6(
    f: &Fixture,
    role: minifactory_model::Role,
    started: u64,
    events: &[minifactory_model::SessionEvent],
) -> minifactory_model::SessionId {
    f.session(
        "MIS-0006".parse().expect("id"),
        role,
        "laptop",
        started,
        events,
    )
}

fn ended_at(at: u64, how: minifactory_model::Ending) -> minifactory_model::SessionEvent {
    minifactory_model::SessionEvent::Ended {
        at: Timestamp::from_unix_seconds(at),
        how,
    }
}

#[test]
fn live_keeps_the_log_of_the_session_that_ended_until_another_session_starts() {
    use minifactory_model::{Ending, Role, SessionEvent};
    let f = super::tests::seeded();
    let now = f.now.as_unix_seconds();
    let first = session_of_mis_6(
        &f,
        Role::Coder,
        now - 300,
        &[ended_at(now - 200, Ending::Exited { code: 0 })],
    );
    append(&log_file(&f, &first.to_string()), "alpha\nbeta\n");
    let mut app = opened(&f, '4', "MIS-0006");
    to_tab(&mut app, "Live");
    let screen = screen_of(&render(&app, 170, 40, false));
    assert!(
        screen.contains("alpha") && screen.contains("beta"),
        "{screen}"
    );
    assert!(
        screen.contains(&format!("{first} · coder · ended · exited 0")),
        "{screen}"
    );
    // Another session of the mission starts: the next reading shows its log, and no end.
    let second = session_of_mis_6(
        &f,
        Role::Reviewer,
        now - 20,
        &[SessionEvent::Heartbeat {
            at: Timestamp::from_unix_seconds(now - 5),
        }],
    );
    append(&log_file(&f, &second.to_string()), "gamma\n");
    app.refresh(read(&f.store, f.now).expect("reads"));
    assert_eq!(app.tickets.last().expect("a ticket").tab_name(), "Live");
    let screen = screen_of(&render(&app, 170, 40, false));
    assert!(screen.contains("gamma"), "{screen}");
    assert!(screen.contains(&second.to_string()), "{screen}");
    assert!(!screen.contains("ended"), "{screen}");
    assert!(
        !screen.contains("alpha") && !screen.contains("beta"),
        "{screen}"
    );
}

#[test]
fn live_of_a_lost_session_says_ended_and_lost() {
    use minifactory_model::{Role, SessionEvent};
    let f = super::tests::seeded();
    let now = f.now.as_unix_seconds();
    let lost = session_of_mis_6(
        &f,
        Role::Fixer,
        now - 7200,
        &[SessionEvent::Lost {
            at: Timestamp::from_unix_seconds(now - 10),
        }],
    );
    append(&log_file(&f, &lost.to_string()), "last words\n");
    let mut app = opened(&f, '4', "MIS-0006");
    to_tab(&mut app, "Live");
    let screen = screen_of(&render(&app, 170, 40, false));
    assert!(
        screen.contains(&format!("{lost} · fixer · ended · lost")),
        "{screen}"
    );
    assert!(screen.contains("last words"), "{screen}");
}

#[test]
fn live_of_an_ended_session_with_no_log_says_so_under_its_header() {
    use minifactory_model::{Ending, Role};
    let f = super::tests::seeded();
    let now = f.now.as_unix_seconds();
    let ended = session_of_mis_6(
        &f,
        Role::Coder,
        now - 300,
        &[ended_at(now - 200, Ending::Interrupted)],
    );
    let mut app = opened(&f, '4', "MIS-0006");
    to_tab(&mut app, "Live");
    let screen = screen_of(&render(&app, 170, 40, false));
    assert!(
        screen.contains(&format!("{ended} · coder · ended · interrupted")),
        "{screen}"
    );
    assert!(
        screen.contains(&format!(
            "{ended} has no log on this machine or in the store."
        )),
        "{screen}"
    );
    assert!(!screen.contains("No session is running"), "{screen}");
}

#[test]
fn live_shows_the_newest_ended_session_when_the_mission_has_several() {
    use minifactory_model::{Ending, Role};
    let f = super::tests::seeded();
    let now = f.now.as_unix_seconds();
    let older = session_of_mis_6(
        &f,
        Role::Coder,
        now - 600,
        &[ended_at(now - 500, Ending::Exited { code: 0 })],
    );
    let newer = session_of_mis_6(
        &f,
        Role::Reviewer,
        now - 300,
        &[ended_at(now - 200, Ending::Exited { code: 1 })],
    );
    append(&log_file(&f, &older.to_string()), "older log\n");
    append(&log_file(&f, &newer.to_string()), "newer log\n");
    let mut app = opened(&f, '4', "MIS-0006");
    to_tab(&mut app, "Live");
    let screen = screen_of(&render(&app, 170, 40, false));
    assert!(
        screen.contains("newer log") && !screen.contains("older log"),
        "{screen}"
    );
    assert!(
        screen.contains(&format!("{newer} · reviewer · ended · exited 1")),
        "{screen}"
    );
}
