//! MIS-0101 milestone 2: the five ledger pages drawn on ratatui's test backend, reached
//! with the keys of DEC-0060 and acted on with the keys of DEC-0028.

use minifactory_model::{Decision, DecisionId, DecisionStatus, Question, QuestionId};

use super::act_tests::{acting, k, play, play_as, typed, with_y};
use super::icons::IconSet;
use super::ledger::{DecisionRow, decisions, drives, initiatives, notes, questions};
use super::ledger_tests::{graded_notes, ledger};
use super::model::read;
use super::pages::Page;
use super::screen_tests::{key, refs, screen_of};
use super::shell_tests::{app_of, press_all, render};
use super::tests::Fixture;
use crate::actor::Actor;
use crossterm::event::KeyCode;

/// The keys of each part, one after the other.
fn keys_of(parts: &[Vec<crossterm::event::KeyEvent>]) -> Vec<crossterm::event::KeyEvent> {
    parts.concat()
}

fn lines_of(screen: &str) -> Vec<&str> {
    screen.lines().collect()
}

/// The line of the screen that holds `id`, and its index. Every id is on one line.
fn row_of<'a>(screen: &'a str, id: &str) -> (usize, &'a str) {
    let found: Vec<(usize, &str)> = lines_of(screen)
        .into_iter()
        .enumerate()
        .filter(|(_, line)| line.contains(id))
        .collect();
    assert_eq!(found.len(), 1, "{id} is on one line:\n{screen}");
    found[0]
}

/// Asserts the words are on the line of `id`, left to right.
fn in_order(screen: &str, id: &str, words: &[&str]) {
    let (_, line) = row_of(screen, id);
    let mut from = 0;
    for word in words {
        let at = line[from..]
            .find(word)
            .unwrap_or_else(|| panic!("{word:?} after column {from} of {id}: {line}"));
        from += at + word.len();
    }
}

fn page(f: &Fixture, digit: &str, width: u16) -> String {
    let mut app = app_of(f);
    press_all(&mut app, typed(digit));
    screen_of(&render(&app, width, 40, false))
}

fn sidebar_of(screen: &str, width: usize) -> String {
    screen
        .lines()
        .map(|line| line.chars().take(width).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn the_sidebar_has_initiatives_under_workshop_and_the_ledger_with_its_four_pages_in_order() {
    let f = ledger();
    for (width, nw) in [(120, 22), (170, 28), (200, 32)] {
        let screen = page(&f, "1", width);
        let side = sidebar_of(&screen, nw);
        let at = |word: &str| {
            side.lines()
                .position(|line| line.contains(word))
                .unwrap_or_else(|| panic!("{word} at {width}:\n{side}"))
        };
        let order = [
            "Workshop",
            "Initiatives",
            "Missions",
            "Sessions",
            "Ledger",
            "Drives",
            "Notes",
            "Decisions",
            "Questions",
            "Project",
            "Settings",
        ];
        for pair in order.windows(2) {
            assert!(at(pair[0]) < at(pair[1]), "{pair:?} at {width}:\n{side}");
        }
        // One blank row before each section's name, none between the entries.
        assert_eq!(at("Initiatives"), at("Workshop") + 1, "{width}");
        assert_eq!(at("Drives"), at("Ledger") + 1, "{width}");
        assert_eq!(at("Questions"), at("Drives") + 3, "{width}");
        // Project is the last entry of the Ledger, with no blank row before it.
        assert_eq!(at("Project"), at("Questions") + 1, "{width}");
        for (word, count) in [
            ("Initiatives", "4"),
            ("Drives", "7"),
            ("Notes", "7"),
            ("Decisions", "5"),
            ("Questions", "3"),
        ] {
            let row = side.lines().nth(at(word)).expect(word).trim_end();
            assert!(row.ends_with(count), "{word} at {width}: {row}");
        }
        // Settings closes the list, with no count.
        let settings = side
            .lines()
            .nth(at("Settings"))
            .expect("Settings")
            .trim_end();
        assert!(settings.ends_with("Settings"), "{width}: {settings}");
    }
}

const SIDEBAR_WORDS: [&str; 12] = [
    "Home",
    "Inbox",
    "Workshop",
    "Initiatives",
    "Missions",
    "Sessions",
    "Ledger",
    "Drives",
    "Notes",
    "Decisions",
    "Questions",
    "Project",
];

#[test]
fn at_20_rows_every_entry_the_selector_and_both_counts_show_at_every_width() {
    let f = ledger();
    let app = app_of(&f);
    for (width, nw) in [(80, 22), (120, 22), (140, 28), (170, 28), (200, 32)] {
        let screen = screen_of(&render(&app, width, 20, false));
        let side = sidebar_of(&screen, nw);
        let at = |word: &str| {
            side.lines()
                .position(|line| line.contains(word))
                .unwrap_or_else(|| panic!("{word} at {width}x20:\n{side}"))
        };
        for word in SIDEBAR_WORDS {
            at(word);
        }
        at(app.project_name());
        assert!(at("Questions") < at("running"), "{width}x20:\n{side}");
        assert!(at("running") < at("queued"), "{width}x20:\n{side}");
    }
}

#[test]
fn at_24_and_40_rows_the_sidebar_keeps_its_blank_rows_and_the_counts_at_the_bottom() {
    let f = ledger();
    let app = app_of(&f);
    for height in [24_u16, 40] {
        let screen = screen_of(&render(&app, 80, height, false));
        let side = sidebar_of(&screen, 22);
        let lines: Vec<&str> = side.lines().collect();
        let at = |word: &str| {
            lines
                .iter()
                .position(|line| line.contains(word))
                .unwrap_or_else(|| panic!("{word} at 80x{height}:\n{side}"))
        };
        let blank = |row: usize| lines[row].trim_matches(|c| c == ' ' || c == '│').is_empty();
        // A blank row after the name, after the project, and before each section's name.
        assert!(blank(at("Minifactory") + 1), "80x{height}:\n{side}");
        assert!(blank(at(app.project_name()) + 1), "80x{height}:\n{side}");
        assert!(blank(at("Workshop") - 1), "80x{height}:\n{side}");
        assert!(blank(at("Ledger") - 1), "80x{height}:\n{side}");
        assert_eq!(at("Home"), at(app.project_name()) + 2, "80x{height}");
        assert_eq!(at("Workshop"), at("Inbox") + 2, "80x{height}");
        assert_eq!(at("Ledger"), at("Sessions") + 2, "80x{height}");
        // The counts at the bottom, three and two rows above the last.
        let last = usize::from(height) - 1;
        assert_eq!(at("running"), last - 2, "80x{height}:\n{side}");
        assert_eq!(at("queued"), last - 1, "80x{height}:\n{side}");
    }
}

#[test]
fn initiatives_are_listed_with_glyph_id_title_bar_and_counts_newest_first() {
    let f = ledger();
    for width in [120, 170] {
        let screen = page(&f, "3", width);
        assert!(lines_of(&screen)[1].contains("Initiatives"), "{screen}");
        let snapshot = read(&f.store, f.now).expect("reads");
        let rows = initiatives(&snapshot);
        let mut previous = 0;
        for row in &rows {
            let count = format!("{}/{}", row.done, row.total);
            in_order(
                &screen,
                &row.id,
                &[
                    row.glyph.glyph(IconSet::Unicode),
                    &row.id,
                    &row.title,
                    &row.bar,
                    &count,
                ],
            );
            let (index, _) = row_of(&screen, &row.id);
            assert!(index > previous, "{} is below the one before it", row.id);
            previous = index;
        }
        // Two of four missions done: the bar is half filled, and says 2/4.
        let (_, line) = row_of(&screen, "INI-0002");
        assert_eq!(line.matches('▮').count(), 5, "{line}");
        assert_eq!(line.matches('▯').count(), 5, "{line}");
        assert!(line.contains("2/4"), "{line}");
    }
}

#[test]
fn drives_are_listed_with_scope_state_and_last_save() {
    let f = ledger();
    for width in [120, 170] {
        let screen = page(&f, "6", width);
        assert!(lines_of(&screen)[1].contains("Drives"), "{screen}");
        let snapshot = read(&f.store, f.now).expect("reads");
        let rows = drives(&snapshot, snapshot.read_at);
        assert_eq!(rows.len(), 7);
        let mut previous = 0;
        for row in &rows {
            in_order(
                &screen,
                &row.id,
                &["▣", &row.id, &row.name, row.scope, row.state],
            );
            let (index, line) = row_of(&screen, &row.id);
            assert!(index > previous, "{}", row.id);
            previous = index;
            if row.saved == "never" {
                assert!(line.contains("never"), "{line}");
            }
        }
    }
}

#[test]
fn notes_are_listed_with_type_grade_status_scope_and_title() {
    let f = ledger();
    for width in [120, 140, 170] {
        let screen = page(&f, "7", width);
        assert!(
            lines_of(&screen)[1].contains("Notes · questions are on page 9"),
            "{screen}"
        );
        let snapshot = read(&f.store, f.now).expect("reads");
        let rows = notes(&snapshot, snapshot.read_at);
        assert_eq!(rows.len(), 13);
        let mut previous = 0;
        for row in &rows {
            // The grade, when the row has one, sits between the type and the status. At 120
            // columns the longest rows have no room for the first pill, which the list
            // leaves out before the others.
            let mut words = vec!["✎", &row.id, &row.title];
            if width > 120 {
                words.push(row.word);
            }
            words.extend(row.grade());
            words.extend([row.status, &row.scope]);
            in_order(&screen, &row.id, &words);
            let (index, _) = row_of(&screen, &row.id);
            assert!(index > previous, "{}", row.id);
            previous = index;
        }
    }
}

const GRADES: [&str; 7] = [
    "critical", "urgent", "high", "medium", "low", "warning", "none",
];

#[test]
fn a_row_of_notes_shows_its_level_severity_or_priority_as_a_pill_between_type_and_status() {
    let f = graded_notes();
    let screen = page(&f, "7", 170);
    let snapshot = read(&f.store, f.now).expect("reads");
    let rows = notes(&snapshot, snapshot.read_at);
    let id_of = |title: &str| {
        rows.iter()
            .find(|row| row.title == title)
            .map(|row| row.id.clone())
            .expect(title)
    };
    for (title, word, grade, status) in [
        ("critical alert", "alert", "critical", "raised"),
        ("high defect", "defect", "high", "open"),
        ("high risk", "risk", "high", "open"),
        ("urgent debt", "debt", "urgent", "open"),
    ] {
        in_order(&screen, &id_of(title), &[title, word, grade, status]);
    }
    // A note, a trap, and a debt or a defect with no stored value have no grade pill.
    for title in [
        "plain note",
        "a trap",
        "unprioritised debt",
        "ungraded defect",
    ] {
        let id = id_of(title);
        let (_, line) = row_of(&screen, &id);
        let after = &line[line.find(title).expect(title) + title.len()..];
        for grade in GRADES {
            assert!(!after.contains(grade), "{title}: {line}");
        }
    }
}

#[test]
fn a_grade_is_red_when_critical_or_urgent_orange_when_high_yellow_when_warning_or_medium_and_dim_when_low()
 {
    use super::draw::{Tone, grade_tone};
    for (grade, tone) in [
        ("critical", Tone::Red),
        ("urgent", Tone::Red),
        ("high", Tone::Orange),
        ("warning", Tone::Yellow),
        ("medium", Tone::Yellow),
        ("low", Tone::Dim),
    ] {
        assert_eq!(grade_tone(grade), tone, "{grade}");
    }
}

/// The page's first name, spelled in two parts so the sources hold it nowhere.
const OLD_WORD: &str = concat!("Note", "books");

#[test]
fn the_ticket_of_a_note_has_notes_in_its_breadcrumb_and_no_screen_says_notebooks() {
    let f = ledger();
    let mut app = app_of(&f);
    press_all(&mut app, vec![k('7'), key(KeyCode::Enter)]);
    let screen = screen_of(&render(&app, 170, 40, false));
    assert!(screen.contains("Notes ›"), "{screen}");
    assert!(!screen.contains(OLD_WORD), "{screen}");
    // Every page, and the help, never use the word.
    for digit in ['1', '2', '3', '4', '5', '6', '7', '8', '9', ','] {
        let mut app = app_of(&f);
        press_all(&mut app, vec![k(digit)]);
        let screen = screen_of(&render(&app, 170, 40, false));
        assert!(!screen.contains(OLD_WORD), "{digit}:\n{screen}");
        press_all(&mut app, vec![k('?')]);
        let help = screen_of(&render(&app, 170, 40, false));
        assert!(!help.contains(OLD_WORD), "help on {digit}:\n{help}");
        assert!(help.contains("Notes"), "help on {digit}:\n{help}");
        // Settings is on the comma, and no line of the help gives it the digit it had.
        assert!(
            help.lines().any(|line| line.contains(",         Settings")),
            "help on {digit}:\n{help}"
        );
        assert!(
            !help.contains("0         Settings"),
            "help on {digit}:\n{help}"
        );
    }
}

#[test]
fn decisions_in_all_four_states_are_listed_with_their_glyph_and_state() {
    let f = ledger();
    for width in [120, 170] {
        let screen = page(&f, "8", width);
        assert!(lines_of(&screen)[1].contains("Decisions"), "{screen}");
        let snapshot = read(&f.store, f.now).expect("reads");
        let rows: Vec<DecisionRow> = decisions(&snapshot);
        let mut states: Vec<&str> = rows.iter().map(|row| row.status.as_str()).collect();
        states.sort_unstable();
        states.dedup();
        assert_eq!(states, ["accepted", "proposed", "rejected", "superseded"]);
        let mut previous = 0;
        for row in &rows {
            in_order(
                &screen,
                &row.id,
                &["◇", &row.id, &row.title, row.status.as_str()],
            );
            let (index, _) = row_of(&screen, &row.id);
            assert!(index > previous, "{}", row.id);
            previous = index;
        }
        // Highest identifier first.
        assert!(row_of(&screen, "DEC-0005").0 < row_of(&screen, "DEC-0001").0);
    }
}

#[test]
fn questions_open_and_answered_blocking_or_not_are_listed_and_the_blocking_ones_have_their_pill() {
    let f = ledger();
    for width in [120, 170] {
        let screen = page(&f, "9", width);
        assert!(lines_of(&screen)[1].contains("Questions"), "{screen}");
        let snapshot = read(&f.store, f.now).expect("reads");
        let rows = questions(&snapshot, snapshot.read_at);
        assert_eq!(rows.len(), 5);
        let mut previous = 0;
        for row in &rows {
            let glyph = if row.open { "◆" } else { "✓" };
            let state = if row.open { "open" } else { "answered" };
            in_order(
                &screen,
                &row.id,
                &[glyph, &row.id, &row.title, &row.scope, state],
            );
            let (index, line) = row_of(&screen, &row.id);
            assert!(index > previous, "{}", row.id);
            previous = index;
            assert_eq!(
                line.contains("blocking"),
                row.blocking,
                "{}: {line}",
                row.id
            );
        }
        assert!(rows.iter().any(|row| row.blocking) && rows.iter().any(|row| !row.blocking));
    }
}

#[test]
fn keys_3_6_7_8_and_9_show_the_ledger_pages_from_every_page() {
    let f = ledger();
    for (digit, page, title) in [
        ('3', Page::Initiatives, "Initiatives"),
        ('6', Page::Drives, "Drives"),
        ('7', Page::Notes, "Notes"),
        ('8', Page::Decisions, "Decisions"),
        ('9', Page::Questions, "Questions"),
    ] {
        for start in ['1', '2', '3', '4', '5', '6', '7', '8', '9'] {
            let mut app = app_of(&f);
            press_all(&mut app, vec![k(start), k(digit)]);
            assert_eq!(app.page, page, "{digit} from {start}");
            let screen = screen_of(&render(&app, 120, 40, false));
            assert!(lines_of(&screen)[1].contains(title), "{digit}:\n{screen}");
        }
    }
}

#[test]
fn enter_opens_the_detail_of_the_selected_row_and_the_selection_stays_on_the_rows() {
    let f = ledger();
    let snapshot = read(&f.store, f.now).expect("reads");
    let at = snapshot.read_at;
    let ids: Vec<(char, Vec<String>)> = vec![
        (
            '3',
            initiatives(&snapshot).into_iter().map(|r| r.id).collect(),
        ),
        (
            '6',
            drives(&snapshot, at).into_iter().map(|r| r.id).collect(),
        ),
        (
            '7',
            notes(&snapshot, at).into_iter().map(|r| r.id).collect(),
        ),
        (
            '8',
            decisions(&snapshot).into_iter().map(|r| r.id).collect(),
        ),
        (
            '9',
            questions(&snapshot, at).into_iter().map(|r| r.id).collect(),
        ),
    ];
    for (digit, ids) in ids {
        for (row, id) in ids.iter().enumerate() {
            let mut app = app_of(&f);
            let mut keys = vec![k(digit)];
            keys.extend(std::iter::repeat_n(key(KeyCode::Down), row));
            keys.push(key(KeyCode::Enter));
            press_all(&mut app, keys);
            let open = app
                .tickets
                .last()
                .unwrap_or_else(|| panic!("{digit} row {row}"));
            assert_eq!(&open.id, id, "{digit} row {row}");
            // The ticket names its record: the old detail's text did.
            let screen = screen_of(&render(&app, 170, 40, false));
            assert!(screen.contains(id.as_str()), "{id}: {screen}");
            press_all(&mut app, vec![key(KeyCode::Esc)]);
            assert!(app.tickets.is_empty());
        }
        // Down past the last row stays on it.
        let mut app = app_of(&f);
        let mut keys = vec![k(digit)];
        keys.extend(std::iter::repeat_n(key(KeyCode::Down), ids.len() + 5));
        keys.push(key(KeyCode::Enter));
        press_all(&mut app, keys);
        assert_eq!(
            app.tickets.last().map(|t| t.id.as_str()),
            ids.last().map(String::as_str)
        );
    }
}

#[test]
fn the_pages_say_so_when_there_is_nothing_to_list() {
    let f = Fixture::empty();
    for (digit, title) in [
        ("3", "Initiatives"),
        ("6", "Drives"),
        ("7", "Notes"),
        ("8", "Decisions"),
        ("9", "Questions"),
    ] {
        let screen = page(&f, digit, 120);
        assert!(lines_of(&screen)[1].contains(title), "{screen}");
        assert!(screen.contains("Nothing here yet."), "{digit}:\n{screen}");
    }
}

fn line_with(screen: &str, word: &str) -> String {
    screen
        .lines()
        .find(|line| line.contains(word))
        .unwrap_or_else(|| panic!("{word:?} missing:\n{screen}"))
        .trim_end()
        .to_owned()
}

fn status_of(f: &Fixture, id: u32) -> DecisionStatus {
    f.store
        .read::<Decision>(DecisionId::new(id))
        .expect("reads")
        .expect("exists")
        .snapshot
        .status
}

#[test]
fn v_and_x_on_a_proposed_decision_confirm_as_on_inbox_and_write_the_same_records() {
    for (act, key_of, status, result) in [
        (
            "accept",
            'v',
            DecisionStatus::Accepted,
            "decision DEC-0001 accepted Use X",
        ),
        (
            "reject",
            'x',
            DecisionStatus::Rejected,
            "decision DEC-0001 rejected Use X",
        ),
    ] {
        // From Inbox: the keys of DEC-0028's tests.
        let inbox = acting();
        let from_inbox = super::act_tests::act_keys(&inbox)
            .into_iter()
            .find(|(name, _)| *name == act)
            .expect(act)
            .1;
        let asked_there = line_with(&play(&inbox, from_inbox.clone()), "[y] run");
        // From the Decisions page, from its row and from its ticket.
        for keys in [
            vec![typed("8"), vec![k(key_of)]],
            vec![typed("8"), vec![key(KeyCode::Enter)], vec![k(key_of)]],
        ] {
            let f = acting();
            let keys: Vec<_> = keys.into_iter().flatten().collect();
            let asked = line_with(&play(&f, keys.clone()), "[y] run");
            assert_eq!(asked, asked_there, "{act}");
            assert!(
                asked.contains(&format!("minifactory decision {act} DEC-0001")),
                "{asked}"
            );
            assert_eq!(
                status_of(&f, 1),
                DecisionStatus::Proposed,
                "nothing before y"
            );
            let screen = play(&f, with_y(keys));
            assert_eq!(status_of(&f, 1), status, "{act}");
            assert!(screen.contains(result), "{act}:\n{screen}");
        }
        // Read-only binds nothing.
        let f = acting();
        let screen = play_as(
            &f,
            Actor::Human,
            true,
            keys_of(&[typed("8"), vec![k(key_of)]]),
        );
        assert!(!screen.contains("[y] run"), "{screen}");
    }
}

#[test]
fn a_on_an_open_question_confirms_as_on_inbox_and_writes_the_same_record() {
    let inbox = acting();
    let from_inbox = super::act_tests::act_keys(&inbox).remove(0).1;
    let asked_there = line_with(&play(&inbox, from_inbox), "[y] run");
    for ticket in [false, true] {
        let f = acting();
        let mut keys = typed("9");
        if ticket {
            keys.push(key(KeyCode::Enter));
        }
        keys.extend(typed("a"));
        keys.extend(typed("ship it"));
        keys.push(key(KeyCode::Enter));
        let asked = line_with(&play(&f, keys.clone()), "[y] run");
        assert_eq!(asked, asked_there, "ticket {ticket}");
        let screen = play(&f, with_y(keys));
        let answered = f
            .store
            .read::<Question>(QuestionId::new(1))
            .expect("reads")
            .expect("exists")
            .snapshot
            .answer
            .expect("answered");
        assert_eq!(answered.text, "ship it");
        assert!(screen.contains("QST-0001 answered"), "{screen}");
    }
}

#[test]
fn an_act_key_binds_only_the_record_it_names_on_each_ledger_page() {
    let f = ledger();
    let before = refs(&f);
    // Decisions: the first row is accepted, the last proposed.
    for act in ['v', 'x', 'a', 'u', 'd', 'h'] {
        let screen = play(&f, keys_of(&[typed("8"), vec![k(act)]]));
        assert!(
            !screen.contains("[y] run"),
            "{act} on an accepted decision:\n{screen}"
        );
    }
    let to_proposed: Vec<_> = std::iter::repeat_n(key(KeyCode::Down), 4).collect();
    for act in ['a', 'u', 'd', 'h'] {
        let screen = play(
            &f,
            keys_of(&[typed("8"), to_proposed.clone(), vec![k(act)]]),
        );
        assert!(
            !screen.contains("[y] run"),
            "{act} on a proposed decision:\n{screen}"
        );
        assert!(!screen.contains("answer QST"), "{act}:\n{screen}");
    }
    for act in ['v', 'x'] {
        let screen = play(
            &f,
            keys_of(&[typed("8"), to_proposed.clone(), vec![k(act)]]),
        );
        assert!(screen.contains("[y] run"), "{act} on DEC-0001:\n{screen}");
    }
    // Questions: the first row is answered, the second open; no other key acts.
    let screen = play(&f, keys_of(&[typed("9"), typed("a")]));
    assert!(
        !screen.contains("answer QST"),
        "a on an answered question:\n{screen}"
    );
    let down = vec![key(KeyCode::Down)];
    let screen = play(&f, keys_of(&[typed("9"), down.clone(), typed("a")]));
    assert!(
        screen.contains("answer QST-0004"),
        "a on an open question:\n{screen}"
    );
    for act in ['v', 'x', 'u', 'd', 'h'] {
        let screen = play(&f, keys_of(&[typed("9"), down.clone(), vec![k(act)]]));
        assert!(
            !screen.contains("[y] run"),
            "{act} on a question:\n{screen}"
        );
        // The row shows the command that answers it, but no input line is open.
        assert!(!screen.contains("Enter submits"), "{act}:\n{screen}");
    }
    // The first row of Initiatives (abandoned) and of Drives has no act key at all; that
    // of Notes is an acknowledged alert, which only `x` acts on (MIS-0119), and `x` is
    // tried last, since carrying it out writes.
    for (digit, acts) in [("3", "avxudh"), ("6", "avxudh"), ("7", "avudh")] {
        for act in acts.chars() {
            let screen = play(&f, keys_of(&[typed(digit), vec![k(act), k('y')]]));
            assert!(
                !screen.contains("[y] run"),
                "{act} on page {digit}:\n{screen}"
            );
        }
    }
    let screen = play(&f, keys_of(&[typed("7"), vec![k('x')]]));
    assert!(
        screen.contains("minifactory note close ALR-0003  [y] run"),
        "{screen}"
    );
    assert_eq!(refs(&f), before, "nothing was written");
}

/// The glyph of each kind, in Unicode, from the identifier's prefix.
const KIND_GLYPHS: [(&str, &str); 5] = [
    ("MIS-", "◆"),
    ("QST-", "?"),
    ("ALR-", "!"),
    ("INI-", "▲"),
    ("DEC-", "◇"),
];

#[test]
fn an_inbox_row_and_the_same_row_of_homes_card_start_with_the_glyph_of_their_kind() {
    let f = ledger();
    let snapshot = read(&f.store, f.now).expect("reads");
    let waiting: Vec<String> = super::pages::inbox(&snapshot, f.now)
        .into_iter()
        .map(|row| row.id)
        .collect();
    for (prefix, _) in KIND_GLYPHS {
        assert!(
            waiting.iter().any(|id| id.starts_with(prefix)),
            "the fixture waits on a {prefix}: {waiting:?}"
        );
    }
    for keys in ["2", "1"] {
        let mut app = app_of(&f);
        press_all(&mut app, typed(keys));
        // Tall enough for every row of Home's card.
        let screen = screen_of(&render(&app, 200, 70, false));
        for id in &waiting {
            let (_, glyph) = KIND_GLYPHS
                .iter()
                .find(|(prefix, _)| id.starts_with(prefix))
                .unwrap_or_else(|| panic!("an unexpected kind: {id}"));
            // The row starts with the glyph, a space and the id; the id also ends the line
            // of a question that waits on a mission, which is not the row of the mission.
            assert!(
                screen.contains(&format!("{glyph} {id}")),
                "{id} on page {keys}:\n{screen}"
            );
        }
    }
}

#[test]
fn a_kind_outside_the_five_keeps_the_mark_of_waiting() {
    use super::icons::Icon;
    use super::pages::kind_icon;
    for (id, icon) in [
        ("MIS-0001", Icon::Mission),
        ("QST-0001", Icon::Question),
        ("ALR-0001", Icon::Alert),
        ("INI-0001", Icon::Initiative),
        ("DEC-0001", Icon::Decision),
        // A risk waits on the human too, and has no glyph of its own.
        ("RSK-0001", Icon::Needs),
        ("DRV-0001", Icon::Needs),
        ("nothing", Icon::Needs),
    ] {
        assert_eq!(kind_icon(id), icon, "{id}");
    }
}
