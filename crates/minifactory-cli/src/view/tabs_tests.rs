//! MIS-0103 milestone 2: the tabs and the editor, drawn on ratatui's test backend and played
//! with scripted keys, on stores made as the other tests of the view make them.

use crossterm::event::KeyCode;
use ratatui::style::Color;

use super::act::Act;
use super::act_tests::{acting, k, typed};
use super::app::{App, Flow, Mode};
use super::ledger_tests::ledger;
use super::look::Look;
use super::model::read;
use super::pages::Page;
use super::saved::SavedViews;
use super::screen_tests::{key, screen_of};
use super::shell_tests::render;
use super::tests::{Fixture, shell_keys};
use super::views::{Field, Filter, ViewPage, defaults};

/// An app over `f` whose views are kept in memory: milestone 3 tests the file.
fn app_of(f: &Fixture) -> App {
    App::new(read(&f.store, f.now).expect("reads"))
        .with_look(Look::still())
        .with_saved(SavedViews::in_memory())
}

fn press(app: &mut App, keys: Vec<crossterm::event::KeyEvent>) {
    for event in keys {
        app.press(event);
    }
}

fn screen(app: &App) -> String {
    screen_of(&render(app, 200, 40, false))
}

fn line_with<'a>(screen: &'a str, word: &str) -> &'a str {
    screen
        .lines()
        .find(|line| line.contains(word))
        .unwrap_or_else(|| panic!("no line with {word:?}:\n{screen}"))
}

/// `n`, a name, a value of the first field of the page checked, Enter: the keys of a new view.
fn new_view(name: &str, downs: usize) -> Vec<crossterm::event::KeyEvent> {
    let mut keys = typed("n");
    keys.extend(typed(name));
    keys.extend(std::iter::repeat_n(key(KeyCode::Down), downs));
    keys.push(k(' '));
    keys.push(key(KeyCode::Enter));
    keys
}

#[test]
fn the_decisions_page_has_its_five_tabs_with_their_counts_and_pending_keeps_proposed_ones() {
    let f = ledger();
    let mut app = app_of(&f);
    press(&mut app, shell_keys("8"));
    assert_eq!(app.page, Page::Decisions);
    let shown = screen(&app);
    let tabs = line_with(&shown, " Accepted ");
    for tab in [
        " All 5 ",
        " Accepted 2 ",
        " Pending 1 ",
        " Expired 1 ",
        " Rejected 1 ",
    ] {
        assert!(tabs.contains(tab), "{tab}: {tabs}");
    }
    assert!(
        tabs.contains("Tab view   n new   e edit   d delete"),
        "{tabs}"
    );
    // The tabs are under the title bar, after a blank row.
    let lines: Vec<&str> = shown.lines().collect();
    let at = lines
        .iter()
        .position(|line| line.contains(" Accepted 2 "))
        .expect("row");
    // The content of the page, right of the sidebar, is blank on the row above the tabs
    // and the title bar is two rows above that, with the rule between.
    let content = |line: &str| line.split('│').nth(1).unwrap_or("").trim().to_owned();
    assert!(content(lines[at - 1]).is_empty(), "{shown}");
    assert!(content(lines[at - 3]).starts_with("Decisions"), "{shown}");
    assert!(lines[at - 2].contains("├"), "{shown}");
    // All shows the five, Pending only the proposed one.
    assert!(
        shown.contains("Accepted one") && shown.contains("Proposed one"),
        "{shown}"
    );
    press(&mut app, shell_keys("]]"));
    let shown = screen(&app);
    assert!(shown.contains("Proposed one"), "{shown}");
    for gone in [
        "Accepted one",
        "Rejected one",
        "Superseded one",
        "Replacement",
    ] {
        assert!(!shown.contains(gone), "{gone}:\n{shown}");
    }
    // The counts do not change with the view.
    assert!(line_with(&shown, " Accepted ").contains(" Pending 1 "));
}

#[test]
fn on_the_missions_board_backlog_leaves_only_draft_and_ready_cards_in_their_columns() {
    let f = ledger();
    let mut app = app_of(&f);
    press(&mut app, shell_keys("4"));
    let all = screen(&app);
    assert!(
        all.contains("In review") && all.contains("Held one"),
        "{all}"
    );
    // Backlog is the third tab.
    press(&mut app, shell_keys("]]"));
    assert_eq!(app.current_index(ViewPage::Missions), 2);
    let shown = screen(&app);
    assert!(
        line_with(&shown, " Backlog ").contains("Tab view"),
        "{shown}"
    );
    for kept in ["Draft one", "Ready one", "Running one"] {
        assert!(shown.contains(kept), "{kept}:\n{shown}");
    }
    for gone in ["In review", "Held one", "Done one"] {
        // The titles of the cards, not the heads of the columns, which stay.
        if gone != "In review" {
            assert!(!shown.contains(gone), "{gone}:\n{shown}");
        }
    }
    // The five columns are still there, and the ones that hold nothing say 0.
    for head in ["Draft", "Ready", "In progress", "In review", "Done"] {
        assert!(shown.contains(head), "{head}:\n{shown}");
    }
    let heads = line_with(&shown, "In progress");
    assert!(
        heads.contains("In progress 0") || heads.contains("In progress  0"),
        "{heads}"
    );
    // The list layout keeps the same missions.
    press(&mut app, typed("t"));
    let listed = screen(&app);
    assert!(
        listed.contains("Draft one") && !listed.contains("Held one"),
        "{listed}"
    );
}

#[test]
fn a_view_moves_the_selection_to_the_first_row_and_the_keys_wrap_around() {
    let f = ledger();
    let mut app = app_of(&f);
    press(&mut app, shell_keys("8"));
    press(&mut app, vec![key(KeyCode::Down), key(KeyCode::Down)]);
    assert_eq!(app.cursor().list, 2);
    // Tab shows Accepted, and the selection returns to its first row.
    press(&mut app, shell_keys("]"));
    assert_eq!(
        (app.current_index(ViewPage::Decisions), app.cursor().list),
        (1, 0)
    );
    press(&mut app, vec![key(KeyCode::Down)]);
    assert_eq!(app.cursor().list, 1);
    // Shift-Tab goes back to All, again on the first row.
    press(&mut app, shell_keys("["));
    assert_eq!(
        (app.current_index(ViewPage::Decisions), app.cursor().list),
        (0, 0)
    );
    // Both wrap: Shift-Tab from the first view reaches the last.
    press(&mut app, vec![key(KeyCode::Down), key(KeyCode::Tab)]);
    assert_eq!(
        (app.current_index(ViewPage::Decisions), app.cursor().list),
        (1, 0)
    );
    press(&mut app, shell_keys("[["));
    assert_eq!(app.current_index(ViewPage::Decisions), 4);
    press(&mut app, shell_keys("]"));
    assert_eq!(app.current_index(ViewPage::Decisions), 0);
    // Each page keeps its own current view.
    press(&mut app, shell_keys("]4"));
    assert_eq!(app.current_index(ViewPage::Missions), 0);
    // The selected row is the first of the view, on a board too.
    press(&mut app, shell_keys("t]"));
    let first = app.selected().expect("a row");
    assert!(first.starts_with("MIS-"), "{first}");
    press(&mut app, vec![key(KeyCode::Down)]);
    press(&mut app, shell_keys("]"));
    assert_eq!(app.cursor().list, 0);
}

#[test]
fn the_view_keys_do_nothing_on_a_page_without_views_and_with_a_ticket_open() {
    let f = ledger();
    let mut app = app_of(&f);
    // Home and Inbox have no tabs.
    for page in ["1", "2"] {
        press(&mut app, typed(page));
        press(&mut app, shell_keys("]nedf["));
        assert!(app.editor.is_none(), "{page}");
    }
    // With a ticket open the page behind it is not the one the keys are for.
    press(&mut app, shell_keys("8"));
    press(&mut app, vec![key(KeyCode::Enter)]);
    assert!(!app.tickets.is_empty());
    press(&mut app, shell_keys("]n"));
    assert!(app.editor.is_none());
    assert_eq!(app.current_index(ViewPage::Decisions), 0);
}

#[test]
fn n_a_name_one_value_checked_and_enter_adds_a_tab_in_the_accent_colour() {
    let f = ledger();
    let mut app = app_of(&f);
    press(&mut app, shell_keys("8"));
    // The card: the name line, then the values of the page's one field.
    press(&mut app, typed("n"));
    assert!(app.editor.is_some());
    let card = screen(&app);
    for word in [
        "New view",
        "Name",
        "STATE",
        "proposed",
        "accepted",
        "superseded",
        "rejected",
    ] {
        assert!(card.contains(word), "{word}:\n{card}");
    }
    assert!(card.contains("space tick"), "{card}");
    // Typing goes to the name; Down moves to the values; Space checks one.
    press(&mut app, typed("Mine to read"));
    press(&mut app, vec![key(KeyCode::Down), key(KeyCode::Down)]);
    press(&mut app, typed(" "));
    assert!(screen(&app).contains("[x] accepted"));
    press(&mut app, vec![key(KeyCode::Enter)]);
    assert!(app.editor.is_none());
    let own = app.saved.own(ViewPage::Decisions);
    assert_eq!(own.len(), 1);
    assert_eq!(own[0].name, "Mine to read");
    assert_eq!(own[0].filter, Filter::of(&[(Field::State, &["accepted"])]));
    // The new view is shown, with the decisions it keeps, and its tab is the sixth.
    assert_eq!(app.current_index(ViewPage::Decisions), 5);
    let shown = screen(&app);
    assert!(
        line_with(&shown, " Mine to read ").contains(" Mine to read 2 "),
        "{shown}"
    );
    assert!(
        shown.contains("Accepted one") && !shown.contains("Proposed one"),
        "{shown}"
    );
    // Away from it, its tab is drawn in the accent colour, and the defaults are not.
    press(&mut app, shell_keys("["));
    let terminal = render(&app, 200, 40, true);
    let buffer = terminal.backend().buffer();
    let row = (0..buffer.area.height)
        .find(|y| {
            (0..buffer.area.width)
                .map(|x| buffer[(x, *y)].symbol())
                .collect::<String>()
                .contains(" Mine to read 2 ")
        })
        .expect("the tabs row");
    let text: Vec<String> = (0..buffer.area.width)
        .map(|x| buffer[(x, row)].symbol().to_owned())
        .collect();
    let at = |word: &str| {
        text.join("")
            .find(word)
            .map(|byte| text.join("")[..byte].chars().count())
    };
    let mine = at("Mine to read").expect("the tab");
    let pending = at("Pending").expect("a default tab");
    let x = u16::try_from(mine).expect("small");
    assert_eq!(buffer[(x, row)].fg, Color::Indexed(208));
    let x = u16::try_from(pending).expect("small");
    assert_ne!(buffer[(x, row)].fg, Color::Indexed(208));
}

#[test]
fn e_on_a_default_view_makes_a_copy_and_leaves_the_default_as_it_was() {
    let f = ledger();
    let mut app = app_of(&f);
    press(&mut app, shell_keys("8"));
    let before = app.views_of(ViewPage::Decisions);
    // Accepted is the second tab: its copy opens with its filter checked and a new name.
    press(&mut app, shell_keys("]e"));
    let editor = app.editor.clone().expect("the editor");
    assert_eq!(editor.name, "Accepted copy");
    assert_eq!(editor.editing, None);
    assert!(editor.ticked.contains(&(Field::State, "accepted")));
    assert!(screen(&app).contains("[x] accepted"));
    press(&mut app, vec![key(KeyCode::Enter)]);
    let after = app.views_of(ViewPage::Decisions);
    assert_eq!(&after[..5], &before[..], "the defaults are unchanged");
    assert_eq!(after[5].name, "Accepted copy");
    assert!(after[5].own);
    assert_eq!(after[5].filter, before[1].filter);
    assert_eq!(app.current_index(ViewPage::Decisions), 5);
    assert_eq!(defaults(ViewPage::Decisions), before);
    // `e` on the human's own view edits it in place: a new name, no new tab.
    press(&mut app, typed("e"));
    assert_eq!(app.editor.as_ref().expect("editor").editing, Some(0));
    press(&mut app, typed("!"));
    press(&mut app, vec![key(KeyCode::Enter)]);
    let after = app.views_of(ViewPage::Decisions);
    assert_eq!(after.len(), 6);
    assert_eq!(after[5].name, "Accepted copy!");
    assert_eq!(app.saved.own(ViewPage::Decisions).len(), 1);
}

#[test]
fn d_removes_one_of_the_humans_views_from_the_tabs() {
    let f = ledger();
    let mut app = app_of(&f);
    press(&mut app, shell_keys("8"));
    press(&mut app, new_view("First", 1));
    press(&mut app, new_view("Second", 2));
    assert_eq!(app.views_of(ViewPage::Decisions).len(), 7);
    // Delete the current one, the second: no confirmation, the first stays, All is shown.
    press(&mut app, typed("d"));
    assert_eq!(app.mode, Mode::Browse);
    let views = app.views_of(ViewPage::Decisions);
    assert_eq!(views.len(), 6);
    assert_eq!(views[5].name, "First");
    assert_eq!(app.current_index(ViewPage::Decisions), 0);
    let shown = screen(&app);
    assert!(
        shown.contains("Second") && shown.contains("deleted"),
        "{shown}"
    );
    assert!(
        !line_with(&shown, " Pending ").contains("Second"),
        "{shown}"
    );
    let names: Vec<&str> = app
        .saved
        .own(ViewPage::Decisions)
        .iter()
        .map(|view| view.name.as_str())
        .collect();
    assert_eq!(names, ["First"]);
    // The last of them.
    press(&mut app, shell_keys("]]]]]d"));
    assert_eq!(app.views_of(ViewPage::Decisions).len(), 5);
    assert!(app.saved.own(ViewPage::Decisions).is_empty());
}

#[test]
fn d_on_a_default_view_writes_nothing_and_says_what_to_do() {
    let f = ledger();
    let mut app = app_of(&f);
    press(&mut app, shell_keys("8"));
    for tab in 0..5 {
        press(&mut app, typed("d"));
        let shown = screen(&app);
        assert!(
            shown.contains("a default view cannot be deleted: e makes an editable copy"),
            "{tab}:\n{shown}"
        );
        assert_eq!(app.views_of(ViewPage::Decisions).len(), 5);
        assert_eq!(app.current_index(ViewPage::Decisions), tab);
        press(&mut app, shell_keys("]"));
    }
    assert!(app.saved.own(ViewPage::Decisions).is_empty());
}

#[test]
fn an_empty_name_and_the_name_of_another_view_are_refused_on_the_card_and_nothing_is_kept() {
    let f = ledger();
    let mut app = app_of(&f);
    press(&mut app, shell_keys("8"));
    // Empty, and only spaces.
    press(&mut app, typed("n"));
    press(&mut app, vec![key(KeyCode::Enter)]);
    assert!(app.editor.is_some());
    let card = screen(&app);
    let error = line_with(&card, "needs a name");
    assert!(
        !error.contains("space tick"),
        "the error is the last line: {error}"
    );
    press(&mut app, typed("  "));
    press(&mut app, vec![key(KeyCode::Enter)]);
    assert!(app.editor.is_some());
    // The name of a default view, and of one of the human's.
    for taken in ["Pending", "All"] {
        press(&mut app, vec![key(KeyCode::Backspace); 20]);
        press(&mut app, typed(taken));
        press(&mut app, vec![key(KeyCode::Enter)]);
        assert!(app.editor.is_some(), "{taken}");
        let card = screen(&app);
        assert!(
            card.contains(&format!("{taken} already")),
            "{taken}:\n{card}"
        );
    }
    assert!(app.saved.own(ViewPage::Decisions).is_empty());
    // Typing again clears the line, Esc closes the card and writes nothing either.
    press(&mut app, typed("x"));
    assert!(app.editor.as_ref().expect("open").error.is_none());
    press(&mut app, vec![key(KeyCode::Esc)]);
    assert!(app.editor.is_none());
    assert!(app.saved.own(ViewPage::Decisions).is_empty());
    // Another view of the human's is a taken name too, its own, when edited, is not.
    press(&mut app, new_view("Mine", 1));
    press(&mut app, typed("n"));
    press(&mut app, typed("Mine"));
    press(&mut app, vec![key(KeyCode::Enter)]);
    assert!(screen(&app).contains("Mine already"));
    press(&mut app, vec![key(KeyCode::Esc)]);
    press(&mut app, typed("e"));
    press(&mut app, vec![key(KeyCode::Enter)]);
    assert!(app.editor.is_none());
    assert_eq!(app.views_of(ViewPage::Decisions).len(), 6);
}

#[test]
fn with_a_mission_in_problem_selected_v_is_the_act_and_d_still_deletes_a_view() {
    let f = acting();
    let mut app = app_of(&f);
    // A view of the human's, which keeps the missions in problem, is the current one.
    press(&mut app, shell_keys("4"));
    press(&mut app, new_view("Stuck", 6));
    assert_eq!(app.views_of(ViewPage::Missions).len(), 6);
    assert_eq!(app.current_index(ViewPage::Missions), 5);
    // MIS-0007 is in problem: it is the one card, in the column In progress.
    press(&mut app, vec![key(KeyCode::Right), key(KeyCode::Right)]);
    assert_eq!(app.selected().as_deref(), Some("MIS-0007"));
    let shown = screen(&app);
    // DEC-0082: `d` belongs to the views; the human gate's act is `v`.
    let tabs = line_with(&shown, " Backlog ");
    assert!(tabs.contains("d delete"), "{tabs}");
    assert_eq!(app.press(k('v')), Flow::Continue);
    let expected = Act::Resolve {
        id: "MIS-0007".to_owned(),
        resolution: minifactory_model::Resolution::Done,
    };
    assert_eq!(app.mode, Mode::Confirm(expected.clone()));
    let shown = screen(&app);
    assert!(shown.contains("mission resolve MIS-0007 done"), "{shown}");
    // No view was deleted, and `y` carries the act out, not a deletion.
    assert_eq!(app.saved.own(ViewPage::Missions).len(), 1);
    assert_eq!(app.press(k('y')), Flow::Carry(expected));
    assert_eq!(app.saved.own(ViewPage::Missions).len(), 1);
    // With a mission that has no such act selected, `d` is a view's again.
    press(&mut app, shell_keys("]"));
    press(&mut app, vec![key(KeyCode::Left), key(KeyCode::Left)]);
    assert_eq!(app.selected().as_deref(), Some("MIS-0005"));
    let shown = screen(&app);
    assert!(
        line_with(&shown, " Backlog ").contains("d delete"),
        "{shown}"
    );
}
