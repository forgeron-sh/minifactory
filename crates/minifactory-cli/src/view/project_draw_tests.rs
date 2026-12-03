//! MIS-0122 milestone 4: the Project page on `0` and the warning line under the project
//! selector, drawn on ratatui's test backend and played with scripted keys.

use std::collections::VecDeque;

use crossterm::event::{KeyCode, KeyEvent};
use minifactory_model::DebtId;
use ratatui::Terminal;
use ratatui::backend::TestBackend;

use super::act_tests::{k, typed};
use super::app::App;
use super::look::Look;
use super::model::read;
use super::pages::Page;
use super::project_tests::{AGENT, AGENT_WITH_MODELS, Repo, human};
use super::screen_tests::{Script, key, refs, screen_of};
use super::shell_tests::{press_all, render};
use super::tests::Fixture;
use super::{Live, Next, event_loop};
use crate::actor::Actor;
use crate::session::Raised;

/// The app over `repo` as the view reads it: the snapshot, and the project read apart.
fn app_for(repo: &Repo) -> App {
    let mut snapshot = read(&repo.f.store, repo.f.now).expect("reads");
    snapshot.project = Some(repo.read());
    App::new(snapshot).with_look(Look::still())
}

/// A repository that `init` and a `sync` left set up, with an `agent.toml` that holds every
/// entry: nothing to warn of.
fn sound() -> Repo {
    let repo = Repo::initialised("");
    repo.agent(Some(AGENT_WITH_MODELS));
    repo
}

/// The first `width` characters of row `row` of `screen`: the sidebar's.
fn side(screen: &str, row: usize, width: usize) -> String {
    screen
        .lines()
        .nth(row)
        .unwrap_or_default()
        .chars()
        .take(width)
        .collect::<String>()
        .trim()
        .to_owned()
}

/// The screen of `app` at `width` by `height`.
fn shown(app: &App, width: u16, height: u16) -> String {
    screen_of(&render(app, width, height, false))
}

/// The row of the sidebar's entries (from row 5, under the warning line) that holds `word`,
/// trimmed.
fn entry(screen: &str, word: &str, width: usize) -> String {
    screen
        .lines()
        .skip(5)
        .map(|line| line.chars().take(width).collect::<String>())
        .find(|line| line.contains(word))
        .unwrap_or_else(|| panic!("{word} missing:\n{screen}"))
        .trim_end()
        .to_owned()
}

#[test]
fn project_closes_the_ledger_before_settings_and_its_count_is_the_number_of_faults() {
    let repo = Repo::new();
    repo.agent(Some(AGENT));
    let screen = shown(&app_for(&repo), 200, 40);
    let rows: Vec<&str> = screen.lines().collect();
    let at = |word: &str| {
        rows.iter()
            .skip(5)
            .position(|row| row.chars().take(32).collect::<String>().contains(word))
            .map(|row| row + 5)
            .unwrap_or_else(|| panic!("{word}:\n{screen}"))
    };
    assert_eq!(at("Project"), at("Questions") + 1);
    assert!(at("Project") < at("Settings"));
    // No authority, and four roles that cannot run: five faults.
    assert!(entry(&screen, "Project", 32).ends_with('5'), "{screen}");
}

#[test]
fn one_unsent_write_names_the_page_on_row_4_on_every_page_and_over_a_ticket() {
    let repo = sound();
    repo.f.mission("A mission", 1);
    repo.synced();
    // One write past the sync: the counter of the debts moves.
    repo.f.store.allocate::<DebtId>(human()).expect("a number");
    for keys in ["1", "2", "4", ",", "4\n"] {
        let mut app = app_for(&repo);
        let events: Vec<KeyEvent> = keys
            .chars()
            .map(|c| if c == '\n' { key(KeyCode::Enter) } else { k(c) })
            .collect();
        press_all(&mut app, events);
        let screen = shown(&app, 200, 40);
        assert_eq!(
            side(&screen, 4, 32),
            "! 1 unsent · Project",
            "{keys:?}\n{screen}"
        );
        // A ticket's card covers the entries: the line is all that shows there.
        if app.tickets.is_empty() {
            assert!(entry(&screen, "Project", 32).ends_with('1'), "{keys:?}");
        }
    }
}

#[test]
fn no_authority_and_a_missing_steward_entry_read_so_and_count_two() {
    let repo = Repo::new();
    repo.agent(Some(
        "command = [\"agent\"]\nprompt = \"p\"\n[models]\nauthor = \"opus\"\nreviewer = \"opus\"\nfixer = \"sonnet\"\n",
    ));
    let screen = shown(&app_for(&repo), 200, 40);
    assert_eq!(
        side(&screen, 4, 32),
        "! no authority +1 · Project",
        "{screen}"
    );
    assert!(entry(&screen, "Project", 32).ends_with('2'), "{screen}");
}

#[test]
fn the_first_fault_is_unsent_then_roles_and_the_roles_are_named_or_counted() {
    let repo = Repo::initialised("");
    repo.agent(Some(
        "command = [\"agent\"]\nprompt = \"p\"\n[models]\nauthor = \"opus\"\nreviewer = \"opus\"\nfixer = \"sonnet\"\n",
    ));
    let screen = shown(&app_for(&repo), 200, 40);
    assert_eq!(
        side(&screen, 4, 32),
        "! steward cannot run · Project",
        "{screen}"
    );
    repo.agent(Some(AGENT));
    let screen = shown(&app_for(&repo), 200, 40);
    assert_eq!(
        side(&screen, 4, 32),
        "! 4 roles cannot run · Project",
        "{screen}"
    );
    // An unsent ref comes before the roles.
    repo.f.store.allocate::<DebtId>(human()).expect("a number");
    let screen = shown(&app_for(&repo), 200, 40);
    assert_eq!(side(&screen, 4, 32), "! 1 unsent +4 · Project", "{screen}");
}

#[test]
fn with_no_fault_row_4_is_blank_and_the_entry_has_no_count() {
    let repo = sound();
    let screen = shown(&app_for(&repo), 200, 40);
    assert_eq!(side(&screen, 4, 32), "", "{screen}");
    assert!(
        entry(&screen, "Project", 32).ends_with("Project"),
        "{screen}"
    );
}

#[test]
fn at_22_columns_the_line_is_cut_with_an_ellipsis_before_the_page_is_named() {
    let repo = Repo::new();
    repo.agent(Some(AGENT));
    let screen = shown(&app_for(&repo), 120, 40);
    let row = side(&screen, 4, 22);
    assert!(row.starts_with("! no authority"), "{row}");
    assert!(row.ends_with('…'), "{row}");
    assert!(!row.contains("Project"), "{row}");
    // The entry's count names the page there.
    assert!(entry(&screen, "Project", 22).ends_with('5'), "{screen}");
}

#[test]
fn the_page_draws_the_four_sections_in_order_with_the_command_under_each_missing_item() {
    let repo = Repo::new();
    repo.agent(Some(AGENT));
    let mut app = app_for(&repo);
    press_all(&mut app, typed("0"));
    assert_eq!(app.page, Page::Project);
    let screen = shown(&app, 200, 60);
    let at = |word: &str| {
        screen
            .lines()
            .position(|line| line.contains(word))
            .unwrap_or_else(|| panic!("{word}:\n{screen}"))
    };
    assert!(at("Configuration") < at("Authority"), "{screen}");
    assert!(at("Authority") < at("Agent"), "{screen}");
    assert!(at("Agent") < at("Rules"), "{screen}");
    assert!(screen.contains("→ minifactory init"), "{screen}");
    assert!(
        screen.contains("→ minifactory init --authority <remote>"),
        "{screen}"
    );
    assert!(screen.contains("no rules"), "{screen}");
    let steward = format!(
        "add steward = \"<model>\" under [models] in {}",
        repo.agent(None).display()
    );
    assert!(screen.contains(&steward), "{screen}");
}

#[test]
fn the_page_of_a_set_up_repository_shows_its_drive_rules_exclusion_authority_and_no_unsent() {
    let repo = sound();
    repo.write(
        ".minifactory/rules.toml",
        super::project_tests::TWO_SMALL_DEBTS,
    );
    let mut app = app_for(&repo);
    press_all(&mut app, typed("0"));
    let screen = shown(&app, 200, 60);
    for text in [
        "DRV-0001",
        "present, 1 rule",
        "/.minifactory/ excluded",
        "origin",
        "0 unsent",
        "small-debts",
        "nothing now",
    ] {
        assert!(screen.contains(text), "{text}:\n{screen}");
    }
    assert!(!screen.contains("→ minifactory sync"), "{screen}");
}

#[test]
fn zero_shows_the_page_from_home_missions_and_over_a_ticket_which_it_closes() {
    let repo = sound();
    repo.f.mission("A mission", 1);
    for start in ["1", "4", "4\n"] {
        let mut app = app_for(&repo);
        let events: Vec<KeyEvent> = start
            .chars()
            .map(|c| if c == '\n' { key(KeyCode::Enter) } else { k(c) })
            .collect();
        press_all(&mut app, events);
        assert_eq!(app.tickets.len(), usize::from(start == "4\n"), "{start:?}");
        press_all(&mut app, typed("0"));
        assert_eq!(app.page, Page::Project, "{start:?}");
        assert!(app.tickets.is_empty(), "{start:?}");
    }
}

#[test]
fn the_act_keys_and_enter_change_nothing_on_the_page() {
    let repo = sound();
    repo.f.mission("A mission", 1);
    let before = refs(&repo.f);
    let mut app = app_for(&repo);
    press_all(&mut app, typed("0"));
    for c in ['v', 'x', 'a', 'h', 'u', 'd', 'y', 'n'] {
        press_all(&mut app, vec![k(c)]);
        assert_eq!(app.page, Page::Project, "{c}");
        assert!(matches!(app.mode, super::app::Mode::Browse), "{c}");
        assert!(app.tickets.is_empty(), "{c}");
    }
    press_all(&mut app, vec![key(KeyCode::Enter)]);
    assert_eq!(app.page, Page::Project);
    assert!(app.tickets.is_empty());
    assert_eq!(refs(&repo.f), before);
    // The key line has no act key, and no saved view is offered.
    let screen = shown(&app, 200, 40);
    for word in ["validate", "abandon", "hold"] {
        assert!(!screen.contains(word), "{word}:\n{screen}");
    }
}

#[test]
fn down_scrolls_a_page_taller_than_the_window_and_up_brings_it_back() {
    let repo = Repo::new();
    repo.agent(Some(AGENT));
    let mut app = app_for(&repo);
    press_all(&mut app, typed("0"));
    let top = shown(&app, 80, 20);
    assert!(top.contains("Configuration"), "{top}");
    assert!(
        !top.contains("Steward"),
        "the page is taller than the window:\n{top}"
    );
    press_all(&mut app, vec![key(KeyCode::Down); 40]);
    let bottom = shown(&app, 80, 20);
    assert!(bottom.contains("Steward"), "{bottom}");
    assert!(!bottom.contains("Configuration"), "{bottom}");
    // Pressing past the end moves nothing that Up does not undo at once.
    press_all(&mut app, vec![key(KeyCode::Up); 40]);
    assert_eq!(shown(&app, 80, 20), top);
}

#[test]
fn the_key_line_and_the_help_name_zero_for_the_project() {
    let repo = sound();
    let mut app = app_for(&repo);
    let screen = shown(&app, 200, 40);
    assert!(
        screen
            .lines()
            .last()
            .unwrap_or_default()
            .contains("0 project"),
        "{screen}"
    );
    press_all(&mut app, typed("?"));
    let help = shown(&app, 200, 40);
    assert!(help.contains("Project"), "{help}");
    assert!(
        help.lines()
            .any(|line| line.contains('0') && line.contains("Project")),
        "{help}"
    );
}

/// Plays `keys` on the `Live` world of `f`, with `projects.toml` and `agent.toml` in
/// `config`, and returns the last screen.
fn play_live(f: &Fixture, config: &std::path::Path, keys: Vec<KeyEvent>) -> String {
    let mut terminal = Terminal::new(TestBackend::new(200, 60)).expect("terminal");
    let mut input = Script(VecDeque::from_iter(keys.into_iter().map(Next::Key)));
    std::fs::write(
        config.join("view.toml"),
        "icons = \"unicode\"\nmotion = false\n",
    )
    .expect("written");
    let raised = || Raised::NONE;
    let mut world = Live::new(
        &f.store,
        Actor::Human,
        Ok(config.join("projects.toml")),
        &raised,
    );
    event_loop(&mut terminal, &mut input, &mut world, false).expect("quits");
    screen_of(&terminal)
}

#[test]
fn a_project_opened_from_the_selector_shows_its_own_project_page() {
    let home = super::tests::seeded();
    let other = sound();
    let config = tempfile::tempdir().expect("config dir");
    std::fs::write(
        config.path().join("projects.toml"),
        format!(
            "[[projects]]\nname = \"alpha\"\npath = \"{}\"\n",
            other.f.path().display()
        ),
    )
    .expect("written");
    std::fs::write(config.path().join("agent.toml"), AGENT_WITH_MODELS).expect("written");
    let enter = || key(KeyCode::Enter);
    let at_home = play_live(&home, config.path(), typed("0"));
    assert!(at_home.contains("none"), "{at_home}");
    assert!(!at_home.contains("DRV-0001"), "{at_home}");
    let mut keys = vec![
        key(KeyCode::Tab),
        key(KeyCode::Up),
        enter(),
        key(KeyCode::Down),
        enter(),
    ];
    keys.extend(typed("0"));
    let there = play_live(&home, config.path(), keys);
    assert!(there.contains("DRV-0001"), "{there}");
    assert!(there.contains("origin"), "{there}");
    assert!(!there.contains("→ minifactory init"), "{there}");
}
