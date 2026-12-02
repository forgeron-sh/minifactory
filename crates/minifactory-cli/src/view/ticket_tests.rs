//! MIS-0102: the tickets of DEC-0060, played with scripted keys on stores made as the other
//! tests of the view make them.

use crossterm::event::KeyEvent;
use minifactory_model::Timestamp;

use super::act_tests::{k, typed};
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
