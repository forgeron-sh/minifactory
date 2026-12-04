//! MIS-0101 milestone 2: the five ledger pages drawn on ratatui's test backend, reached
//! with the keys of DEC-0060 and acted on with the keys of DEC-0028.

use minifactory_model::{Decision, DecisionId, DecisionStatus, Question, QuestionId};

use super::act_tests::{acting, k, play, play_as, typed, with_y};
use super::icons::IconSet;
use super::ledger::{DecisionRow, decisions, drives, initiatives};
use super::ledger_tests::ledger;
use super::model::read;
use super::pages::Page;
use super::screen_tests::{key, refs, screen_of};
use super::shell_tests::{app_of, press_all, render};
use super::tests::{Fixture, keys_to};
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

#[test]
fn initiatives_are_listed_with_glyph_id_title_bar_and_counts_newest_first() {
    let f = ledger();
    for width in [120, 170] {
        let screen = page(&f, "3", width);
        assert!(lines_of(&screen)[2].contains("Initiatives"), "{screen}");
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
        let screen = page(&f, &keys_to(Page::Drives), width);
        assert!(lines_of(&screen)[2].contains("Drives"), "{screen}");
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
fn decisions_in_all_four_states_are_listed_with_their_glyph_and_state() {
    let f = ledger();
    for width in [120, 170] {
        let screen = page(&f, &keys_to(Page::Decisions), width);
        assert!(lines_of(&screen)[2].contains("Decisions"), "{screen}");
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
fn enter_opens_the_detail_of_the_selected_row_and_the_selection_stays_on_the_rows() {
    let f = ledger();
    let snapshot = read(&f.store, f.now).expect("reads");
    let at = snapshot.read_at;
    let ids: Vec<(Page, Vec<String>)> = vec![
        (
            Page::Initiatives,
            initiatives(&snapshot).into_iter().map(|r| r.id).collect(),
        ),
        (
            Page::Drives,
            drives(&snapshot, at).into_iter().map(|r| r.id).collect(),
        ),
        (
            Page::Decisions,
            decisions(&snapshot).into_iter().map(|r| r.id).collect(),
        ),
    ];
    for (digit, ids) in ids {
        for (row, id) in ids.iter().enumerate() {
            let mut app = app_of(&f);
            let mut keys = typed(&keys_to(digit));
            keys.extend(std::iter::repeat_n(key(KeyCode::Down), row));
            keys.push(key(KeyCode::Enter));
            press_all(&mut app, keys);
            let open = app
                .tickets
                .last()
                .unwrap_or_else(|| panic!("{digit:?} row {row}"));
            assert_eq!(&open.id, id, "{digit:?} row {row}");
            // The ticket names its record: the old detail's text did.
            let screen = screen_of(&render(&app, 170, 40, false));
            assert!(screen.contains(id.as_str()), "{id}: {screen}");
            press_all(&mut app, vec![key(KeyCode::Esc)]);
            assert!(app.tickets.is_empty());
        }
        // Down past the last row stays on it.
        let mut app = app_of(&f);
        let mut keys = typed(&keys_to(digit));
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
        (Page::Initiatives, "Initiatives"),
        (Page::Drives, "Drives"),
        (Page::Decisions, "Decisions"),
    ] {
        let screen = page(&f, &keys_to(digit), 120);
        assert!(lines_of(&screen)[2].contains(title), "{screen}");
        assert!(screen.contains("Nothing here yet."), "{digit:?}:\n{screen}");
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
            vec![typed(&keys_to(Page::Decisions)), vec![k(key_of)]],
            vec![
                typed(&keys_to(Page::Decisions)),
                vec![key(KeyCode::Enter)],
                vec![k(key_of)],
            ],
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
            keys_of(&[typed(&keys_to(Page::Decisions)), vec![k(key_of)]]),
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
        // Questions are answered from the Inbox: its row, and the ticket it opens.
        let mut keys = typed("2");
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
fn an_act_key_binds_only_the_record_it_names_on_initiatives_drives_and_decisions() {
    let f = ledger();
    let before = refs(&f);
    // Decisions: the first row is accepted, the last proposed.
    for act in ['v', 'x', 'a', 'u', 'd', 'h'] {
        let screen = play(
            &f,
            keys_of(&[typed(&keys_to(Page::Decisions)), vec![k(act)]]),
        );
        assert!(
            !screen.contains("[y] run"),
            "{act} on an accepted decision:\n{screen}"
        );
    }
    let to_proposed: Vec<_> = std::iter::repeat_n(key(KeyCode::Down), 4).collect();
    for act in ['a', 'u', 'd', 'h'] {
        let screen = play(
            &f,
            keys_of(&[
                typed(&keys_to(Page::Decisions)),
                to_proposed.clone(),
                vec![k(act)],
            ]),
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
            keys_of(&[
                typed(&keys_to(Page::Decisions)),
                to_proposed.clone(),
                vec![k(act)],
            ]),
        );
        assert!(screen.contains("[y] run"), "{act} on DEC-0001:\n{screen}");
    }
    // The first row of Initiatives (abandoned) and of Drives has no act key at all.
    for page in [Page::Initiatives, Page::Drives] {
        for act in "avxudh".chars() {
            let screen = play(&f, keys_of(&[typed(&keys_to(page)), vec![k(act), k('y')]]));
            assert!(
                !screen.contains("[y] run"),
                "{act} on page {page:?}:\n{screen}"
            );
        }
    }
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
