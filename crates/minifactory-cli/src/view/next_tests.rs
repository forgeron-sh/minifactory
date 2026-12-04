//! MIS-0118: the next command of each record that waits on the human, from the one
//! function `status` uses, and where the view shows it.

use std::collections::BTreeMap;

use minifactory_model::alert::Alert;
use minifactory_model::note::{Level, NoteAuthor, NoteLink, NoteScope};
use minifactory_model::{
    AlertId, Declaration, EntityId, InitiativeEvent, MilestoneEvent, MissionId, SessionId,
    Timestamp,
};
use minifactory_store::Record;

use crossterm::event::KeyCode;

use super::act_tests::{acting, goto, k};
use super::app::App;
use super::draw::sidebar_width;
use super::model::{Section, read};
use super::pages::{Page, inbox};
use super::screen_tests::{key, screen_of};
use super::shell_tests::{app_of, press_all, render};
use super::tests::{Fixture, seeded, shell_keys};
use crate::actor::Actor;

/// A raised alert on the project.
fn raise(f: &Fixture, title: &str) -> AlertId {
    let human = crate::drive::role_of(Actor::Human);
    let id = f.store.allocate::<AlertId>(human).expect("id");
    let alert = Alert::write(
        id,
        title,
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
    id
}

/// `acting()` and one record of each kind of the next set that it lacks:
///
/// In the set: MIS-0005 draft, MIS-0007 problem, MIS-0003 held with a recorded `next` that
/// is not the release command, DEC-0001 proposed, INI-0001 draft, QST-0001 blocking,
/// QST-0002 not blocking, ALR-0001 raised, MIS-0009 an orphan.
///
/// Outside it: MIS-0006 ready, MIS-0001 running with a session (not an orphan), MIS-0004
/// done, DEC-0002 accepted, INI-0002 active, QST-0003 answered, ALR-0002 acknowledged and
/// SES-0001, a session.
pub(super) fn next_set() -> Fixture {
    let f = acting();
    let (orphan, milestones) = f.mission("Orphan", 1);
    f.declare(
        orphan,
        vec![
            Declaration::Validate,
            Declaration::Milestone(MilestoneEvent::Started {
                milestone: milestones[0],
            }),
        ],
    );
    assert_eq!(orphan, MissionId::new(9));
    f.initiative("Draft goal", vec![]);
    let active = f.initiative("Active goal", vec![]);
    let human = crate::drive::role_of(Actor::Human);
    f.store
        .append::<minifactory_model::Initiative>(
            active,
            f.store
                .read::<minifactory_model::Initiative>(active)
                .expect("reads")
                .expect("exists")
                .head
                .into(),
            &Record::Event(InitiativeEvent::Activated { initiative: active }),
            human,
        )
        .expect("activated");
    let session = SessionId::new(1);
    f.ask_free(MissionId::new(1), session, "Later?");
    f.ask_free(MissionId::new(1), session, "Answered later?");
    crate::question::answer_in(&f.store, Actor::Human, "QST-0003", "yes").expect("answered");
    raise(&f, "Disk almost full");
    let seen = raise(&f, "Seen already");
    f.here(|| crate::note::acknowledge(&seen.to_string()))
        .expect("acknowledged");
    let decision = f
        .store
        .allocate::<minifactory_model::DecisionId>(human)
        .expect("id");
    f.store
        .append::<minifactory_model::Decision>(
            decision,
            None,
            &Record::Created(minifactory_model::Decision::new(decision, "Use Y")),
            human,
        )
        .expect("decision");
    crate::decision::accept_in(&f.store, Actor::Human, "DEC-0002").expect("accepted");
    f
}

/// What the plain form of `status` says for each id: the text after `next `.
fn status_next(f: &Fixture) -> BTreeMap<String, String> {
    let snapshot = read(&f.store, f.now).expect("reads");
    let output = crate::status::waiting_output(&f.store, &snapshot.orphans).expect("status");
    let mut by_id = BTreeMap::new();
    let mut last = String::new();
    for line in output.text().lines() {
        if let Some(rest) = line.strip_prefix("waits ") {
            last = rest.split(' ').next().unwrap_or_default().to_owned();
        } else if let Some(command) = line.strip_prefix("next ") {
            by_id.insert(last.clone(), command.to_owned());
        }
    }
    by_id
}

const IN_THE_SET: [&str; 9] = [
    "MIS-0005", "MIS-0007", "MIS-0003", "DEC-0001", "INI-0001", "QST-0001", "QST-0002", "ALR-0001",
    "MIS-0009",
];
const OUTSIDE: [&str; 8] = [
    "MIS-0006", "MIS-0001", "MIS-0004", "DEC-0002", "INI-0002", "QST-0003", "ALR-0002", "SES-0001",
];

#[test]
fn the_views_next_command_of_each_record_is_the_next_line_of_status() {
    let f = next_set();
    let snapshot = read(&f.store, f.now).expect("reads");
    let said = status_next(&f);
    assert_eq!(said.len(), IN_THE_SET.len(), "{said:?}");
    for id in IN_THE_SET {
        let expected = said
            .get(id)
            .unwrap_or_else(|| panic!("status prints no next line for {id}: {said:?}"));
        assert_eq!(snapshot.next_command(id).as_ref(), Some(expected), "{id}");
    }
    // The held mission's own recorded command, and an orphan's run.
    assert_eq!(
        snapshot.next_command("MIS-0003").as_deref(),
        Some("minifactory show MIS-0003")
    );
    assert_eq!(
        snapshot.next_command("MIS-0009").as_deref(),
        Some("minifactory run MIS-0009")
    );
}

#[test]
fn a_record_outside_the_next_set_has_no_next_command() {
    let f = next_set();
    let snapshot = read(&f.store, f.now).expect("reads");
    for id in OUTSIDE {
        assert_eq!(snapshot.next_command(id), None, "{id}");
    }
    assert_eq!(snapshot.next_command("MIS-9999"), None);
}

/// The screen of `app` at `width` by 40, with colour, as the key line tests read it.
fn shown(app: &App, width: u16) -> String {
    screen_of(&render(app, width, 40, true))
}

/// The key line: the last row of the screen, or inside the card of an open ticket.
fn last_line(screen: &str) -> String {
    let line = screen
        .lines()
        .rev()
        .find(|line| line.contains("read now"))
        .or_else(|| screen.lines().last());
    line.unwrap_or_default().trim().to_owned()
}

/// The page of `digit`, selecting `id` by moving down (every page but the boards). The
/// questions (`9`) and the notes (`7`) have no page since DEC-0076: those waiting are on the
/// Inbox.
fn select(app: &mut App, digit: char, id: &str) {
    let digit = match digit {
        '7' | '9' => '2',
        other => other,
    };
    press_all(app, shell_keys(&digit.to_string()));
    for _ in 0..60 {
        if app.selected().as_deref() == Some(id) {
            return;
        }
        app.press(key(KeyCode::Down));
    }
    panic!("{id} cannot be selected on page {digit}");
}

/// Missions, on its board, with `id` selected.
fn on_board(f: &Fixture, id: &str) -> App {
    let mut app = app_of(f);
    press_all(&mut app, goto(f, Section::Queued, id));
    assert_eq!(app.selected().as_deref(), Some(id));
    app
}

fn arrows(screen: &str) -> Vec<&str> {
    screen
        .lines()
        .filter(|line| line.contains("→ minifactory"))
        .collect()
}

#[test]
fn each_inbox_row_has_its_next_command_on_the_line_under_its_title() {
    let f = next_set();
    let said = status_next(&f);
    let mut app = app_of(&f);
    app.press(k('2'));
    let screen = shown(&app, 200);
    let lines: Vec<Vec<char>> = screen.lines().map(|line| line.chars().collect()).collect();
    // The window starts after the sidebar and two columns of frame; the title is after the
    // glyph, the identifier and their gaps.
    let left = usize::from(sidebar_width(200)) + 2;
    for id in IN_THE_SET {
        let command = &said[id];
        let at = lines
            .iter()
            .position(|line| line.iter().skip(left + 4).take(8).collect::<String>() == id)
            .unwrap_or_else(|| panic!("{id} has no row:\n{screen}"));
        let under: String = lines[at + 1].iter().skip(left).collect();
        assert_eq!(
            under.trim_end().trim_end_matches('│').trim_end(),
            format!("{}→ {command}", " ".repeat(14)),
            "{id}"
        );
    }
    assert_eq!(arrows(&screen).len(), IN_THE_SET.len(), "{screen}");
}

#[test]
fn the_inbox_still_moves_one_record_at_a_time_with_two_lines_a_row() {
    let f = next_set();
    let rows = inbox(&read(&f.store, f.now).expect("reads"), f.now);
    assert_eq!(rows.len(), IN_THE_SET.len());
    let mut app = app_of(&f);
    app.press(k('2'));
    for (at, row) in rows.iter().enumerate() {
        assert_eq!(app.selected().as_deref(), Some(row.id.as_str()));
        assert_eq!(app.cursor_of(Page::Inbox).list, at);
        app.press(key(KeyCode::Down));
    }
    // The last record stays selected.
    assert_eq!(
        app.selected().as_deref(),
        rows.last().map(|row| row.id.as_str())
    );
}

#[test]
fn the_selected_card_of_the_board_shows_its_next_command_and_only_while_selected() {
    let f = next_set();
    let said = status_next(&f);
    for id in ["MIS-0005", "MIS-0007", "MIS-0003", "MIS-0009"] {
        let app = on_board(&f, id);
        let screen = shown(&app, 200);
        assert_eq!(
            arrows(&screen).len(),
            1,
            "{id} shows its command on its card:\n{screen}"
        );
        // A card is narrow: the command is cut with `…` where the card ends.
        let head: String = said[id].chars().take(20).collect();
        assert!(
            arrows(&screen)[0].contains(&format!("→ {head}")),
            "{id}:\n{screen}"
        );
    }
    // A ready mission is outside the set: no arrow anywhere. And once the selection
    // moves off a card, the card has its last line again.
    let app = on_board(&f, "MIS-0006");
    let screen = shown(&app, 200);
    assert!(arrows(&screen).is_empty(), "{screen}");
    let mut app = on_board(&f, "MIS-0005");
    press_all(&mut app, vec![key(KeyCode::Right)]);
    let screen = screen_of(&render(&app, 200, 40, true));
    assert!(arrows(&screen).is_empty(), "{screen}");
}

#[test]
fn the_selected_row_of_each_list_shows_its_next_command_in_place_of_its_pills() {
    let f = next_set();
    let said = status_next(&f);
    // Missions as a list, Decisions and Initiatives. The questions and notes have no list
    // since DEC-0076: on the Inbox every row shows its command.
    let cases = [
        ('4', "MIS-0005"),
        ('4', "MIS-0003"),
        ('8', "DEC-0001"),
        ('3', "INI-0001"),
    ];
    for (digit, id) in cases {
        let mut app = app_of(&f);
        if digit == '4' {
            press_all(&mut app, shell_keys("4t"));
        }
        select(&mut app, digit, id);
        let screen = shown(&app, 200);
        let shown = arrows(&screen);
        assert_eq!(shown.len(), 1, "{id}:\n{screen}");
        assert!(
            shown[0].contains(&format!("→ {}", said[id])),
            "{id}: {}",
            shown[0]
        );
        assert!(shown[0].contains(id), "{id}: {}", shown[0]);
    }
    // Outside the set: an arrow nowhere.
    for (digit, id) in [('4', "MIS-0006"), ('8', "DEC-0002"), ('3', "INI-0002")] {
        let mut app = app_of(&f);
        if digit == '4' {
            press_all(&mut app, shell_keys("4t"));
        }
        select(&mut app, digit, id);
        let screen = shown(&app, 200);
        assert!(arrows(&screen).is_empty(), "{id}:\n{screen}");
    }
}

/// The rows of the properties card of the ticket on `screen`, from the one that says
/// `next`, as one text. The card is `side` columns wide.
fn next_property(screen: &str, side: usize) -> Option<String> {
    let lines: Vec<Vec<char>> = screen.lines().map(|line| line.chars().collect()).collect();
    let title: Vec<char> = " Properties ".chars().collect();
    let (at, x) = lines.iter().enumerate().find_map(|(at, line)| {
        line.windows(title.len())
            .position(|window| window == title.as_slice())
            .map(|x| (at, x.saturating_sub(1)))
    })?;
    let side_of =
        |line: &Vec<char>| -> String { line.iter().skip(x + 1).take(side - 2).collect::<String>() };
    let wall = *lines.get(at + 1)?.get(x)?;
    let mut rows = Vec::new();
    for line in &lines[at + 1..] {
        if line.get(x) != Some(&wall) {
            break;
        }
        rows.push(side_of(line).trim().to_owned());
    }
    let first = rows
        .iter()
        .position(|row| row.contains("next minifactory"))?;
    // The glyph of the row comes before the word.
    let head = rows[first].split_once("next ").map(|(_, rest)| rest)?;
    let mut text = format!("next {head}");
    for row in &rows[first + 1..] {
        text.push(' ');
        text.push_str(row);
    }
    Some(text)
}

#[test]
fn the_ticket_of_each_record_in_the_next_set_ends_its_properties_with_the_command_whole_at_the_narrow_width()
 {
    let f = next_set();
    let said = status_next(&f);
    for (digit, id) in [
        ('2', "MIS-0005"),
        ('2', "MIS-0007"),
        ('2', "MIS-0003"),
        ('2', "MIS-0009"),
        ('2', "DEC-0001"),
        ('2', "QST-0001"),
        ('2', "INI-0001"),
        ('2', "ALR-0001"),
    ] {
        let mut app = app_of(&f);
        select(&mut app, digit, id);
        f.here(|| app.press(key(KeyCode::Enter)));
        assert_eq!(app.tickets.last().map(|t| t.id.as_str()), Some(id));
        // 100 columns: the card is the narrow one, 28 columns.
        let screen = shown(&app, 100);
        let property = next_property(&screen, 28)
            .unwrap_or_else(|| panic!("{id} has no next property:\n{screen}"));
        assert_eq!(property, format!("next {}", said[id]), "{id}");
    }
}

#[test]
fn a_ticket_of_a_ready_mission_and_of_a_session_has_no_next_property() {
    let f = next_set();
    let mut app = app_of(&f);
    press_all(&mut app, goto(&f, Section::Queued, "MIS-0006"));
    f.here(|| app.press(key(KeyCode::Enter)));
    assert_eq!(app.tickets.last().map(|t| t.id.as_str()), Some("MIS-0006"));
    let screen = shown(&app, 100);
    assert!(screen.contains("Properties"), "{screen}");
    assert_eq!(next_property(&screen, 28), None, "{screen}");
    assert!(!last_line(&screen).contains("next minifactory"), "{screen}");
    let mut app = app_of(&f);
    press_all(&mut app, shell_keys("5"));
    f.here(|| app.press(key(KeyCode::Enter)));
    let screen = shown(&app, 100);
    assert!(screen.contains("Properties"), "{screen}");
    assert_eq!(next_property(&screen, 28), None, "{screen}");
}

#[test]
fn the_key_line_shows_the_next_command_of_the_selected_record_after_the_act_keys() {
    let f = next_set();
    let said = status_next(&f);
    for id in IN_THE_SET {
        let mut app = app_of(&f);
        select(&mut app, '2', id);
        let line = last_line(&shown(&app, 200));
        let command = &said[id];
        assert!(line.contains(&format!("next {command}")), "{id}: {line}");
        // After the act keys of the record, before the keys of the screen.
        let at = line.find("next ").expect("next");
        let pages = line.find("1-0 pages").expect("the keys of the screen");
        assert!(at < pages, "{id}: {line}");
        assert!(line.ends_with("q quit"), "{id}: {line}");
    }
    // Home's Needs you card: the selected row.
    let mut app = app_of(&f);
    app.press(k('1'));
    let first = app.selected().expect("a row");
    let line = last_line(&shown(&app, 200));
    assert!(line.contains(&format!("next {}", said[&first])), "{line}");
}

#[test]
fn the_key_line_shows_none_for_a_record_outside_the_next_set() {
    let f = next_set();
    let app = on_board(&f, "MIS-0006");
    assert!(!last_line(&shown(&app, 200)).contains("next minifactory"));
    let mut app = app_of(&f);
    select(&mut app, '8', "DEC-0002");
    assert!(!last_line(&shown(&app, 200)).contains("next minifactory"));
}

#[test]
fn the_key_line_names_the_ticket_record_when_the_selection_is_another_record() {
    let f = next_set();
    let rows = inbox(&read(&f.store, f.now).expect("reads"), f.now);
    // The alert is above two rows: acknowledging it moves what the selection points at.
    let alert = rows
        .iter()
        .position(|row| row.id == "ALR-0001")
        .expect("the alert waits");
    let (open, other) = (rows[alert + 1].id.clone(), rows[alert + 2].id.clone());
    let mut app = app_of(&f);
    select(&mut app, '2', &open);
    f.here(|| app.press(key(KeyCode::Enter)));
    f.here(|| crate::note::acknowledge("ALR-0001"))
        .expect("acknowledged");
    app.refresh(read(&f.store, f.now).expect("reads"));
    assert_eq!(app.tickets.last().map(|t| t.id.clone()), Some(open.clone()));
    assert_eq!(app.selected(), Some(other.clone()));
    let said = status_next(&f);
    let line = last_line(&shown(&app, 200));
    assert!(line.contains(&format!("next {}", said[&open])), "{line}");
    assert!(!line.contains(&said[&other]), "{line}");
}

#[test]
fn read_only_still_shows_the_next_command_and_binds_no_act() {
    let f = next_set();
    let said = status_next(&f);
    let mut app = app_of(&f).read_only();
    select(&mut app, '2', "MIS-0005");
    assert!(app.keys().is_empty());
    let line = last_line(&shown(&app, 200));
    assert!(
        line.contains(&format!("next {}", said["MIS-0005"])),
        "{line}"
    );
    assert!(!line.contains("validate"), "{line}");
}

/// `seeded()` with a held mission whose recorded command is long.
fn long_hold() -> Fixture {
    let f = seeded();
    let (held, _) = f.mission("Held with a long command", 1);
    f.declare(
        held,
        vec![
            Declaration::Validate,
            Declaration::Hold {
                reason: "the merge needs a human".to_owned(),
                next:
                    "minifactory mission release MIS-0007 and then minifactory run MIS-0007 --step"
                        .to_owned(),
            },
        ],
    );
    assert_eq!(held, MissionId::new(7));
    f
}

#[test]
fn a_long_command_is_whole_at_200_columns_and_left_off_the_key_line_when_it_does_not_fit() {
    let f = long_hold();
    let command = "minifactory mission release MIS-0007 and then minifactory run MIS-0007 --step";
    let mut app = app_of(&f);
    select(&mut app, '2', "MIS-0007");
    let line = last_line(&shown(&app, 200));
    assert!(line.contains(&format!("next {command}")), "{line}");
    // At 100 columns it does not fit beside the keys: none of it is there, and the way out
    // is.
    let line = last_line(&shown(&app, 100));
    assert!(!line.contains("next"), "{line}");
    assert!(!line.contains("minifactory"), "{line}");
    assert!(line.ends_with("q quit"), "{line}");
    // The ticket's properties hold it whole at the narrow width.
    f.here(|| app.press(key(KeyCode::Enter)));
    let screen = shown(&app, 100);
    assert_eq!(
        next_property(&screen, 28),
        Some(format!("next {command}")),
        "{screen}"
    );
}
