//! MIS-0123: the shell of DEC-0076 and DEC-0082, its sidebar, its keys and its act table,
//! the Inbox order of DEC-0083 shared with `status`, and the boards of DEC-0081.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use minifactory_model::{Declaration, MissionState};

use super::act::{ACTS, Record};
use super::act_tests::{acting, goto, k, typed};
use super::app::{App, Focus, Mode};
use super::look::Look;
use super::model::{Section, read};
use super::pages::{Layout, Page, SLOTS, inbox};
use super::saved::SavedViews;
use super::screen_tests::{key, refs, screen_of};
use super::shell_tests::{app_of, press_all, render};
use super::tests::{Fixture, keys_to, seeded};
use super::ticket::Ticket;
use super::views::ViewPage;

fn back_tab() -> KeyEvent {
    KeyEvent::new(KeyCode::BackTab, KeyModifiers::SHIFT)
}

/// The rows of the sidebar, `width` columns, of a screen.
fn side_rows(screen: &str, width: usize) -> Vec<String> {
    screen
        .lines()
        .map(|line| line.chars().take(width).collect::<String>())
        .collect()
}

/// The row of the sidebar that names `name` alone, as an entry or a title.
fn row_of(rows: &[String], name: &str) -> usize {
    rows.iter()
        .position(|row| {
            row.split_whitespace()
                .any(|word| word == name || word.trim_end_matches(char::is_numeric) == name)
        })
        .unwrap_or_else(|| panic!("{name} is not in the sidebar:\n{}", rows.join("\n")))
}

#[test]
fn the_sidebar_lists_home_inbox_a_blank_row_the_built_pages_by_section_and_preferences_last() {
    let f = seeded();
    let app = app_of(&f);
    let order = [
        "Home",
        "Inbox",
        "Deliveries",
        "Decisions",
        "Tickets",
        "Knowledge",
        "Product",
        "Build",
        "Missions",
        "Checks",
        "Factory",
        "Sessions",
        "Drives",
        "Settings",
        "Preferences",
    ];
    let screen = screen_of(&render(&app, 120, 44, false));
    let rows = side_rows(&screen, 22);
    let at: Vec<usize> = order.iter().map(|name| row_of(&rows, name)).collect();
    assert!(at.windows(2).all(|pair| pair[0] < pair[1]), "{screen}");
    // A blank row after Inbox, before each section and before Preferences.
    let blank = |row: usize| rows[row].trim().is_empty();
    assert_eq!(at[2], at[1] + 2, "{screen}");
    assert!(blank(at[1] + 1), "{screen}");
    for title in [5, 7, 10, 14] {
        assert!(blank(at[title] - 1), "{}:\n{screen}", order[title]);
    }
    // Preferences is the last page, above the counts.
    assert!(at[13] < row_of(&rows, "running"), "{screen}");

    // Short of room the blank rows go first, and every page stays.
    let short = screen_of(&render(&app, 120, 22, false));
    let rows = side_rows(&short, 22);
    let at: Vec<usize> = order.iter().map(|name| row_of(&rows, name)).collect();
    assert!(at.windows(2).all(|pair| pair[1] == pair[0] + 1), "{short}");
}

#[test]
fn keys_1_to_0_open_the_built_pages_and_say_when_a_page_is_not_built_yet() {
    let f = seeded();
    for (c, opens) in [
        ('1', Some(Page::Home)),
        ('2', Some(Page::Inbox)),
        ('3', Some(Page::Deliveries)),
        ('4', Some(Page::Tickets)),
        ('5', Some(Page::Product)),
        ('6', None),
        ('7', Some(Page::Missions)),
        ('8', None),
        ('9', None),
        ('0', None),
    ] {
        let mut app = app_of(&f);
        press_all(&mut app, typed("2"));
        app.press(k(c));
        match opens {
            Some(page) => {
                assert_eq!(app.page, page, "{c}");
                assert_eq!(app.result, None, "{c}");
            }
            None => {
                assert_eq!(app.page, Page::Inbox, "{c} opens nothing");
                let name = SLOTS
                    .iter()
                    .find(|slot| slot.key == Some(c))
                    .map(|slot| slot.name)
                    .expect("a slot");
                let said = format!("{c} {name}: not built yet");
                assert_eq!(app.result.as_deref(), Some(said.as_str()), "{c}");
                let screen = screen_of(&render(&app, 140, 40, false));
                let last = screen.lines().last().unwrap_or_default();
                assert!(last.contains(&said), "{c}: {last}");
            }
        }
    }
}

#[test]
fn no_page_is_named_notebooks_questions_notes_or_project() {
    // DEC-0062's settings are the Preferences page; Settings is the factory's (DEC-0074).
    let gone = ["Notebooks", "Questions", "Notes", "Project"];
    for page in Page::ALL {
        assert!(!gone.contains(&page.title()), "{page:?}");
    }
    // Questions is still a word of the table, as a ticket type under Tickets (DEC-0076),
    // which no page lists yet; it is not the Questions page DEC-0076 retires.
    for slot in &SLOTS {
        let ticket_type = slot.ticket_type && slot.page.is_none();
        assert!(
            !gone.contains(&slot.name) || (slot.name == "Questions" && ticket_type),
            "{}",
            slot.name
        );
    }
    // Each built page has its slot, and the sidebar names it once.
    for page in Page::ALL {
        let slots = SLOTS.iter().filter(|slot| slot.page == Some(page)).count();
        assert_eq!(slots, 1, "{page:?}");
    }
}

#[test]
fn tab_and_shift_tab_step_the_saved_views_of_missions_and_sessions_and_brackets_no_longer_do() {
    let f = seeded();
    for (page, views) in [
        (Page::Missions, ViewPage::Missions),
        (Page::Sessions, ViewPage::Sessions),
    ] {
        let mut app = app_of(&f).with_saved(SavedViews::in_memory());
        press_all(&mut app, typed(&keys_to(page)));
        assert_eq!(app.page, page);
        let last = app.views_of(views).len() - 1;
        app.press(key(KeyCode::Tab));
        assert_eq!(app.current_index(views), 1, "{page:?}");
        app.press(back_tab());
        assert_eq!(app.current_index(views), 0, "{page:?}");
        app.press(back_tab());
        assert_eq!(app.current_index(views), last, "{page:?} wraps");
        app.press(key(KeyCode::Tab));
        assert_eq!(app.current_index(views), 0, "{page:?} wraps");
        for c in ['[', ']', 'f'] {
            app.press(k(c));
            assert_eq!(app.current_index(views), 0, "{page:?} {c}");
            assert_eq!(app.focus, Focus::Content, "{page:?} {c}");
        }
    }
}

#[test]
fn lt_moves_the_focus_between_the_sidebar_and_the_content_from_any_page() {
    let f = seeded();
    for page in Page::ALL {
        let mut app = app_of(&f);
        press_all(&mut app, typed(&keys_to(page)));
        assert_eq!((app.page, app.focus), (page, Focus::Content), "{page:?}");
        app.press(k('<'));
        assert_eq!((app.page, app.focus), (page, Focus::Sidebar), "{page:?}");
        app.press(k('<'));
        assert_eq!((app.page, app.focus), (page, Focus::Content), "{page:?}");
    }
}

/// The mission of `f` in `state` as `target` reads it, and the keys that select it.
fn mission_in(f: &Fixture, state: &str) -> (String, Vec<KeyEvent>) {
    let snapshot = read(&f.store, f.now).expect("reads");
    for (id, mission) in &snapshot.missions {
        let section = match mission.state {
            MissionState::Done | MissionState::Abandoned => Section::Done,
            MissionState::Running
            | MissionState::Checks
            | MissionState::Review
            | MissionState::Human => Section::Running,
            MissionState::Draft
            | MissionState::Ready
            | MissionState::Problem
            | MissionState::Held => Section::Queued,
        };
        let keys = goto(f, section, id);
        let mut app = app_of(f);
        press_all(&mut app, keys.clone());
        if app
            .target()
            .is_some_and(|target| target.id == *id && target.state == state)
        {
            return (id.clone(), keys);
        }
    }
    let seen: Vec<Option<(String, &str)>> = snapshot
        .missions
        .keys()
        .map(|id| {
            let mut app = app_of(f);
            press_all(&mut app, goto(f, Section::Queued, id));
            app.target().map(|target| (target.id, target.state))
        })
        .collect();
    panic!("no mission is {state}: {seen:?}");
}

#[test]
fn an_act_key_in_a_state_the_table_does_not_list_writes_nothing_and_the_key_line_says_why() {
    let f = acting();
    super::act_tests::add_running(&f);
    for (state, c, when) in [
        ("running", 'v', "draft"),
        ("done", 'h', "ready, running, review, queued"),
    ] {
        let (id, keys) = mission_in(&f, state);
        let before = refs(&f);
        let mut app = app_of(&f);
        press_all(&mut app, keys);
        app.press(k(c));
        assert_eq!(app.mode, Mode::Browse, "{c} on {id}");
        let said = format!("{c} does nothing on {id}, which is {state}: it acts when {when}");
        let screen = screen_of(&render(&app, 200, 40, false));
        let last = screen.lines().last().unwrap_or_default();
        assert!(last.contains(&said), "{last}");
        // Nothing waits for a `y` either.
        app.press(k('y'));
        assert_eq!(refs(&f), before, "{c} on {id}");
    }
}

#[test]
fn read_only_binds_no_act_of_the_table_on_any_record() {
    let running = acting();
    super::act_tests::add_running(&running);
    // The ledger fixture's tickets are the human's, so in the backlog: one waits in triage.
    super::tickets_tests::ticket(
        &running,
        minifactory_model::TicketType::Request,
        "Waits in triage",
        true,
    );
    // And one the triage agent recommended on, whose keys are `y` and `n` too.
    let recommended = super::tickets_tests::ticket(
        &running,
        minifactory_model::TicketType::Request,
        "Recommended in triage",
        true,
    );
    super::recommend_tests::recommend(
        &running,
        recommended,
        minifactory_model::Advice::Accept {
            priority: minifactory_model::note::Priority::High,
        },
    );
    let mut walked = Vec::new();
    for f in [running, super::ledger_tests::ledger()] {
        walk_read_only(&f, &mut walked);
    }
    // Every row of the table, in every state it names, was pressed.
    for act in &ACTS {
        for state in act.states {
            assert!(
                walked.contains(&(act.record, *state, act.key)),
                "{:?} {state} {} was not walked",
                act.record,
                act.key
            );
        }
    }
    for record in Record::ALL {
        assert!(
            walked.iter().any(|(walked, _, _)| *walked == record),
            "{record:?}"
        );
    }
}

/// Every act of the table that a record of `f` is in a state for, pressed under
/// `--read-only` on its ticket: nothing starts and nothing is written.
fn walk_read_only(f: &Fixture, walked: &mut Vec<(Record, &'static str, char)>) {
    let before = refs(f);
    let snapshot = read(&f.store, f.now).expect("reads");
    let ledger = &snapshot.ledger;
    let mut ids: Vec<String> = snapshot.missions.keys().cloned().collect();
    ids.extend(ledger.decisions.iter().map(|d| d.id.to_string()));
    ids.extend(ledger.questions.iter().map(|q| q.id.to_string()));
    ids.extend(ledger.deliveries.iter().map(|i| i.id.to_string()));
    ids.extend(ledger.notes.iter().map(|n| n.id.clone()));
    for id in &ids {
        let mut app = App::new(read(&f.store, f.now).expect("reads"))
            .with_look(Look::still())
            .read_only();
        let Some(ticket) = Ticket::open(&app.snapshot, id) else {
            continue;
        };
        app.tickets.push(ticket);
        let Some(target) = app.target() else {
            continue;
        };
        assert!(app.keys().is_empty(), "{id}: {:?}", app.keys());
        for act in ACTS
            .iter()
            .filter(|act| act.record == target.record && act.states.contains(&target.state))
        {
            app.press(k(act.key));
            assert_eq!(app.mode, Mode::Browse, "{id} {}", act.key);
            let said = format!("{} does nothing: the view is read-only", act.key);
            assert_eq!(app.result.as_deref(), Some(said.as_str()), "{id}");
            app.press(k('y'));
            walked.push((act.record, target.state, act.key));
        }
    }
    assert_eq!(refs(f), before);
}

#[test]
fn status_and_the_inbox_list_the_same_records_in_the_same_order() {
    let f = acting();
    let snapshot = read(&f.store, f.now).expect("reads");
    let states: Vec<MissionState> = snapshot
        .missions
        .values()
        .map(|mission| mission.state)
        .collect();
    for state in [
        MissionState::Held,
        MissionState::Draft,
        MissionState::Problem,
    ] {
        assert!(states.contains(&state), "{state:?}");
    }
    let output = crate::status::waiting_output(&f.store, &[]).expect("inbox");
    let json: serde_json::Value = serde_json::from_str(&output.json_line()).expect("json");
    let status: Vec<String> = json["items"]
        .as_array()
        .expect("items")
        .iter()
        .map(|item| item["id"].as_str().expect("id").to_owned())
        .collect();
    let view: Vec<String> = inbox(&snapshot, f.now)
        .iter()
        .map(|row| row.id.clone())
        .collect();
    assert_eq!(status, view);
    // DEC-0083: the question first, then the decision, then the missions: the draft, the
    // held one and the one at the human gate.
    let at = |id: &str| view.iter().position(|row| row == id).expect(id);
    assert!(at("QST-0001") < at("DEC-0001"), "{view:?}");
    assert!(at("DEC-0001") < at("MIS-0005"), "{view:?}");
    assert!(at("MIS-0005") < at("MIS-0003"), "{view:?}");
    assert!(at("MIS-0003") < at("MIS-0007"), "{view:?}");
}

#[test]
fn the_done_view_holds_records_off_the_board_and_is_drawn_as_a_list() {
    let f = acting();
    let (gone, _) = f.mission("Given up", 1);
    f.declare(gone, vec![Declaration::Abandon]);
    let mut app = app_of(&f).with_saved(SavedViews::in_memory());
    press_all(&mut app, typed("7"));
    let done = app
        .views_of(ViewPage::Missions)
        .iter()
        .position(|view| view.name == "Done")
        .expect("a Done view");
    for _ in 0..done {
        app.press(key(KeyCode::Tab));
    }
    assert_eq!(app.missions_layout, Layout::Board);
    assert_eq!(app.missions_layout_shown(), Layout::List);
    let screen = screen_of(&render(&app, 200, 50, false));
    assert!(screen.contains(&gone.to_string()), "{screen}");
    assert!(!screen.contains("In progress"), "no column:\n{screen}");
    // The list reaches the abandoned mission, last, and Enter opens it.
    let rows: usize = app.missions_shown().iter().map(Vec::len).sum();
    for _ in 1..rows {
        app.press(key(KeyCode::Down));
    }
    assert_eq!(app.selected(), Some(gone.to_string()));
    f.here(|| app.press(key(KeyCode::Enter)));
    assert_eq!(
        app.tickets.last().map(|ticket| ticket.id.clone()),
        Some(gone.to_string())
    );
}

#[test]
fn no_mission_card_row_or_filter_shows_a_lane() {
    let f = super::ledger_tests::ledger();
    super::ticket_draw_tests::full_mission(&f);
    let snapshot = read(&f.store, f.now).expect("reads");
    // MIS-0124 took the lane out of the model: the mission with every other property set
    // stands for the one that had a lane.
    let full = snapshot
        .missions
        .values()
        .find(|mission| mission.mission.title == "Fully described")
        .map(|mission| mission.mission.id.to_string())
        .expect("the fully described mission");
    for list in [false, true] {
        let mut app = app_of(&f).with_saved(SavedViews::in_memory());
        press_all(&mut app, typed("7"));
        if list != (app.missions_layout_shown() == Layout::List) {
            app.press(k('t'));
        }
        let screen = screen_of(&render(&app, 200, 50, false));
        assert!(screen.contains(&full), "list {list}:\n{screen}");
        assert!(!screen.to_lowercase().contains("lane"), "{screen}");
        assert!(!screen.contains("full"), "{screen}");
        // The editor of a view offers no lane either.
        app.press(k('n'));
        assert!(app.editor.is_some());
        let editor = screen_of(&render(&app, 200, 50, false));
        assert!(!editor.to_lowercase().contains("lane"), "{editor}");
    }
}
