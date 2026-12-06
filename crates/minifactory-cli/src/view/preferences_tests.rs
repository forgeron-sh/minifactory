//! MIS-0104 milestone 3: `view.toml` and the Settings page, played with scripted keys on a
//! temporary configuration directory and on stores made as the other tests of the view
//! make them.

use std::collections::VecDeque;
use std::path::PathBuf;

use crossterm::event::{KeyCode, KeyEvent};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::style::Color;

use super::act_tests::{k, typed};
use super::app::App;
use super::icons::IconSet;
use super::pages::{Layout, Page};
use super::screen_tests::{Script, key, screen_of};
use super::settings::{FILE, Settings, Values, parse, render};
use super::shell_tests::{app_of, render as drawn};
use super::tests::{Fixture, keys_to, seeded, shell_keys};
use super::theme::Theme;
use super::{Next, event_loop};
use crate::actor::Actor;
use crate::session::Raised;

/// A configuration directory: `view.toml` goes in its `minifactory` folder.
struct Config {
    dir: tempfile::TempDir,
}

impl Config {
    fn new() -> Self {
        Self {
            dir: tempfile::tempdir().expect("config dir"),
        }
    }

    fn file(&self) -> PathBuf {
        self.dir.path().join("minifactory").join(FILE)
    }

    fn put(&self, text: &str) {
        std::fs::create_dir_all(self.dir.path().join("minifactory")).expect("folder");
        std::fs::write(self.file(), text).expect("written");
    }

    fn text(&self) -> String {
        std::fs::read_to_string(self.file()).expect("a file")
    }

    fn settings(&self) -> Settings {
        Settings::open(Ok(self.file()), None)
    }
}

fn app_with(f: &Fixture, settings: Settings) -> App {
    app_of(f).with_settings(settings)
}

fn press(app: &mut App, keys: Vec<KeyEvent>) {
    for event in keys {
        app.press(event);
    }
}

fn enter() -> KeyEvent {
    key(KeyCode::Enter)
}

fn down(times: usize) -> Vec<KeyEvent> {
    vec![key(KeyCode::Down); times]
}

/// The keys that put the selection on row `row` of the Settings page: a theme for 0 to 5,
/// then Motion, Forge background and Icons.
fn on_row(row: usize) -> Vec<KeyEvent> {
    let mut keys = typed(&keys_to(Page::Preferences));
    keys.extend(down(row));
    keys
}

fn terminal_of(app: &App) -> Terminal<TestBackend> {
    drawn(app, 200, 40, true)
}

fn screen(app: &App) -> String {
    screen_of(&terminal_of(app))
}

fn last_line(app: &App) -> String {
    screen(app)
        .lines()
        .last()
        .expect("a line")
        .trim()
        .to_owned()
}

/// The colour of the count on the Inbox row of the sidebar.
fn inbox_count_colour(terminal: &Terminal<TestBackend>) -> Color {
    let buffer = terminal.backend().buffer();
    for y in 0..buffer.area.height {
        let row: String = (0..32).map(|x| buffer[(x, y)].symbol()).collect();
        if row.contains("Inbox") {
            let x = (0..32)
                .rev()
                .find(|x| buffer[(*x, y)].symbol() != " ")
                .expect("a count");
            assert!(buffer[(x, y)].symbol().chars().all(|c| c.is_ascii_digit()));
            return buffer[(x, y)].fg;
        }
    }
    panic!("no Inbox row");
}

#[test]
fn choosing_quench_and_pressing_enter_recolours_the_inbox_count_at_once_and_keeps_the_theme() {
    let f = seeded();
    let config = Config::new();
    let mut app = app_with(&f, config.settings());
    assert_eq!(inbox_count_colour(&terminal_of(&app)), Color::Indexed(208));
    press(&mut app, on_row(2));
    // Moving does not apply it.
    assert_eq!(inbox_count_colour(&terminal_of(&app)), Color::Indexed(208));
    assert!(!config.file().exists());
    press(&mut app, vec![enter()]);
    assert_eq!(inbox_count_colour(&terminal_of(&app)), Color::Indexed(44));
    assert_eq!(app.look.theme, Theme::Quench);
    assert!(
        config.text().contains("theme = \"Quench\""),
        "{}",
        config.text()
    );
    // A restart on the same directory draws it again.
    let again = app_with(&f, config.settings());
    assert_eq!(inbox_count_colour(&terminal_of(&again)), Color::Indexed(44));
}

#[test]
fn enter_toggles_the_switches_and_cycles_the_icons_and_each_change_is_written_whole() {
    let f = seeded();
    let config = Config::new();
    let mut app = app_with(&f, config.settings());
    press(&mut app, on_row(6));
    press(&mut app, vec![enter()]);
    assert!(!app.look.motion);
    assert!(
        config.text().contains("motion = false"),
        "{}",
        config.text()
    );
    press(&mut app, down(1));
    press(&mut app, vec![enter()]);
    assert!(!app.look.backdrop);
    assert!(config.text().contains("backdrop = false"));
    press(&mut app, vec![enter()]);
    assert!(app.look.backdrop);
    press(&mut app, down(1));
    for (set, word) in [
        (IconSet::Unicode, "unicode"),
        (IconSet::Ascii, "ascii"),
        (IconSet::Nerd, "nerd"),
    ] {
        press(&mut app, vec![enter()]);
        assert_eq!(app.look.icons, set);
        assert!(
            config.text().contains(&format!("icons = \"{word}\"")),
            "{}",
            config.text()
        );
    }
    let kept = parse(&config.text()).expect("a file that reads back");
    assert!(!kept.look.motion && kept.look.backdrop);
    assert_eq!(kept.look.icons, IconSet::Nerd);
    assert!(!config.dir.path().join("minifactory/view.toml.tmp").exists());
}

#[test]
fn the_file_is_written_in_the_format_of_dec_0062() {
    let values = Values::default();
    assert_eq!(
        render(&values),
        "theme = \"Ember\"\nmotion = true\nbackdrop = true\nicons = \"nerd\"\n\n[layout]\nmissions = \"board\"\nsessions = \"board\"\ntickets = \"board\"\n"
    );
    assert_eq!(parse(&render(&values)), Ok(values));
    let changed = Values {
        missions: Layout::List,
        ..values
    };
    assert_eq!(parse(&render(&changed)), Ok(changed));
}

#[test]
fn a_missing_file_and_a_missing_key_give_the_default_and_no_file_is_made_until_a_change() {
    let f = seeded();
    let config = Config::new();
    let app = app_with(&f, config.settings());
    assert_eq!(app.look, super::look::Look::default());
    assert_eq!(app.missions_layout, Layout::Board);
    assert!(!config.file().exists());
    assert_eq!(config.settings().note(), None);
    config.put("theme = \"Arc\"\n");
    let app = app_with(&f, config.settings());
    assert_eq!(app.look.theme, Theme::Arc);
    assert_eq!(app.look.icons, IconSet::Nerd);
    assert!(app.look.motion && app.look.backdrop);
    assert_eq!(config.text(), "theme = \"Arc\"\n", "reading never writes");
}

#[test]
fn t_on_missions_is_kept_and_a_restart_on_the_same_directory_shows_a_list() {
    let f = seeded();
    let config = Config::new();
    let mut app = app_with(&f, config.settings());
    press(&mut app, shell_keys("4"));
    assert_eq!(app.missions_layout, Layout::Board);
    assert!(screen(&app).contains("In progress"));
    press(&mut app, typed("t"));
    assert_eq!(app.missions_layout, Layout::List);
    assert!(
        config.text().contains("missions = \"list\"")
            && config.text().contains("sessions = \"board\""),
        "{}",
        config.text()
    );
    let mut again = app_with(&f, config.settings());
    assert_eq!(again.missions_layout, Layout::List);
    assert_eq!(again.sessions_layout, Layout::Board);
    press(&mut again, shell_keys("4"));
    let shown = screen(&again);
    assert!(
        !shown.contains("In progress"),
        "a list has no columns:\n{shown}"
    );
    assert!(shown.contains("MIS-0001"), "{shown}");
    // And back, for Sessions too.
    press(&mut again, shell_keys("5t"));
    assert!(config.text().contains("sessions = \"list\""));
    press(&mut again, shell_keys("4t"));
    assert!(config.text().contains("missions = \"board\""));
}

#[test]
fn with_read_only_enter_says_so_and_the_file_is_unchanged_and_t_switches_for_the_session() {
    let f = seeded();
    let config = Config::new();
    let mine = "theme = \"Arc\"\nicons = \"unicode\"\n";
    config.put(mine);
    let mut app = app_with(&f, config.settings()).read_only();
    // The file is still read.
    assert_eq!(app.look.theme, Theme::Arc);
    press(&mut app, on_row(2));
    press(&mut app, vec![enter()]);
    let line = last_line(&app);
    assert!(line.contains("read-only"), "{line}");
    assert_eq!(app.look.theme, Theme::Arc, "nothing is applied");
    assert_eq!(config.text(), mine);
    // Every row is refused the same way.
    for row in [6, 7, 8] {
        press(&mut app, on_row(row));
        press(&mut app, vec![enter()]);
        assert!(last_line(&app).contains("read-only"), "row {row}");
    }
    assert_eq!(config.text(), mine);
    // `t` moves the page for the session, and writes nothing.
    press(&mut app, shell_keys("4t"));
    assert_eq!(app.missions_layout, Layout::List);
    assert_eq!(config.text(), mine);
}

#[test]
fn a_project_of_the_selector_or_of_view_all_is_only_read_and_nothing_is_written() {
    let f = seeded();
    let config = Config::new();
    for (back, said) in [(false, "selector"), (true, "view --all")] {
        let mut app = app_with(&f, config.settings())
            .with_context(super::Context {
                selector: false,
                back,
            })
            .read_only();
        if !back {
            app.viewing = Some("other".to_owned());
        }
        press(&mut app, on_row(0));
        press(&mut app, vec![enter()]);
        let line = last_line(&app);
        assert!(
            line.contains("cannot change settings") && line.contains(said),
            "{said}: {line}"
        );
        assert!(!config.file().exists(), "{said}");
        press(&mut app, shell_keys("4t"));
        assert!(!config.file().exists(), "{said}");
    }
}

#[test]
fn a_file_that_does_not_parse_or_names_something_unknown_is_refused_whole_naming_the_key() {
    let cases = [
        ("theme = \"Rust\"\n", "theme"),
        ("theme = 3\n", "theme"),
        ("motion = \"yes\"\n", "motion"),
        ("backdrop = 1\n", "backdrop"),
        ("icons = \"emoji\"\n", "icons"),
        ("colour = \"red\"\n", "colour"),
        ("[layout]\nmissions = \"grid\"\n", "layout.missions"),
        ("[layout]\nsessions = true\n", "layout.sessions"),
        ("[layout]\ninbox = \"list\"\n", "inbox"),
        ("layout = \"list\"\n", "layout"),
        ("theme = \n", "TOML"),
    ];
    let f = seeded();
    for (text, key_at_fault) in cases {
        let config = Config::new();
        config.put(text);
        let settings = config.settings();
        let note = settings.note().unwrap_or_default().to_owned();
        assert!(
            note.contains(FILE) && note.contains(key_at_fault),
            "{text:?}: {note}"
        );
        assert_eq!(
            settings.values(),
            Values::default(),
            "{text:?}: every default applies"
        );
        // A valid line next to the fault does not rescue the file.
        let mut app = app_with(&f, settings);
        assert_eq!(app.look.theme, Theme::Ember);
        let shown = last_line(&app);
        assert!(
            shown.contains(FILE) && shown.contains(key_at_fault),
            "{text:?}: {shown}"
        );
        press(&mut app, on_row(2));
        press(&mut app, vec![enter()]);
        assert_eq!(app.look.theme, Theme::Ember, "{text:?}");
        assert_eq!(config.text(), text, "{text:?}: byte for byte");
        press(&mut app, shell_keys("4t"));
        assert_eq!(
            app.missions_layout,
            Layout::Board,
            "{text:?}: t is refused too"
        );
        assert_eq!(config.text(), text, "{text:?}");
    }
}

#[test]
fn a_theme_that_is_not_one_of_the_six_starts_ember_names_the_file_and_theme_and_refuses_the_change()
{
    let f = seeded();
    let config = Config::new();
    let text = "theme = \"Rust\"\nmotion = false\n";
    config.put(text);
    let mut app = app_with(&f, config.settings());
    assert_eq!(app.look.theme, Theme::Ember);
    assert!(
        app.look.motion,
        "the whole file is refused, motion included"
    );
    let status = screen(&app).lines().last().expect("a line").to_owned();
    assert!(
        status.contains("view.toml") && status.contains("theme"),
        "{status}"
    );
    press(&mut app, on_row(1));
    press(&mut app, vec![enter()]);
    let line = last_line(&app);
    assert!(
        line.contains("view.toml") && line.contains("theme"),
        "{line}"
    );
    assert_eq!(app.look.theme, Theme::Ember);
    assert_eq!(config.text(), text);
}

#[test]
fn with_the_configuration_inside_the_working_tree_nothing_is_read_or_written() {
    let f = seeded();
    let inside = f.path().join("xdg").join("minifactory").join(FILE);
    std::fs::create_dir_all(inside.parent().expect("folder")).expect("folder");
    let planted = "theme = \"Arc\"\n";
    std::fs::write(&inside, planted).expect("planted");
    let settings = Settings::open(Ok(inside.clone()), Some(&f.store));
    let mut app = app_with(&f, settings);
    assert_eq!(app.look.theme, Theme::Ember, "the planted file is not read");
    assert!(last_line(&app).contains("inside"), "{}", last_line(&app));
    press(&mut app, on_row(3));
    press(&mut app, vec![enter()]);
    assert!(last_line(&app).contains("inside"));
    assert_eq!(app.look.theme, Theme::Ember);
    // `t` still switches the page for the session.
    press(&mut app, shell_keys("4t"));
    assert_eq!(app.missions_layout, Layout::List);
    assert_eq!(std::fs::read_to_string(&inside).expect("read"), planted);
}

#[test]
fn a_write_that_fails_changes_nothing_says_why_and_leaves_no_temporary_file() {
    let f = seeded();
    let config = Config::new();
    let settings = config.settings();
    assert_eq!(settings.note(), None, "a missing file is no fault");
    let mut app = app_with(&f, settings);
    // A folder where the file goes: the rename over it fails.
    std::fs::create_dir_all(config.file()).expect("folder");
    press(&mut app, on_row(1));
    press(&mut app, vec![enter()]);
    assert_eq!(app.look.theme, Theme::Ember, "nothing changed");
    assert!(
        last_line(&app).contains("cannot write"),
        "{}",
        last_line(&app)
    );
    assert!(!config.dir.path().join("minifactory/view.toml.tmp").exists());
    press(&mut app, shell_keys("4t"));
    assert_eq!(
        app.missions_layout,
        Layout::Board,
        "t is undone with its write"
    );
}

#[test]
fn the_page_lists_the_themes_with_their_swatches_in_their_own_colours_and_the_three_sections() {
    let f = seeded();
    let mut app = app_of(&f);
    press(&mut app, typed(&keys_to(Page::Preferences)));
    let terminal = terminal_of(&app);
    let shown = screen_of(&terminal);
    for word in [
        "THEME",
        "HOME PAGE",
        "DISPLAY",
        "Motion",
        "Forge background",
        "Icons",
    ] {
        assert!(shown.contains(word), "{word}:\n{shown}");
    }
    for theme in Theme::ALL {
        assert!(shown.contains(theme.name()), "{}", theme.name());
        assert!(shown.contains(theme.words()), "{}", theme.words());
    }
    // The swatch of a theme is drawn in its own steps while Ember is the current theme.
    let buffer = terminal.backend().buffer();
    for theme in Theme::ALL {
        let y = (0..buffer.area.height)
            .find(|y| {
                let row: String = (0..buffer.area.width)
                    .map(|x| buffer[(x, *y)].symbol())
                    .collect();
                row.contains(theme.name()) && row.contains("██")
            })
            .unwrap_or_else(|| panic!("{} row:\n{shown}", theme.name()));
        let colours: Vec<Color> = (0..buffer.area.width)
            .filter(|x| buffer[(*x, y)].symbol() == "█")
            .step_by(2)
            .map(|x| buffer[(x, y)].fg)
            .collect();
        let wanted: Vec<Color> = (0..10)
            .filter_map(|k| theme.step(super::theme::Depth::Rich, k))
            .collect();
        assert_eq!(colours, wanted, "{}", theme.name());
    }
    // The current theme has its mark, the others do not.
    let ember = shown
        .lines()
        .find(|line| line.contains("Ember"))
        .expect("Ember");
    let arc = shown
        .lines()
        .find(|line| line.contains("Arc"))
        .expect("Arc");
    assert!(ember.contains('●') || ember.contains('*'), "{ember}");
    assert!(!arc.contains('●'), "{arc}");
}

#[test]
fn preferences_closes_the_sidebar_above_its_counts() {
    let f = seeded();
    let app = app_of(&f);
    let shown = screen(&app);
    let rows: Vec<&str> = shown.lines().collect();
    let at = |word: &str| {
        rows.iter()
            .position(|row| row.chars().take(32).collect::<String>().contains(word))
    };
    assert!(at("Drives").is_some(), "{shown}");
    assert!(at("Drives") < at("Preferences"), "{shown}");
    assert!(at("Preferences") < at("queued"), "{shown}");
    assert!(at("Drives") < at("Settings"), "{shown}");
    assert!(at("Settings") < at("Preferences"), "{shown}");
}

#[test]
fn the_loop_reads_the_file_once_and_draws_with_it() {
    use super::Live;
    let f = seeded();
    let config = Config::new();
    config.put("icons = \"ascii\"\ntheme = \"Quench\"\n");
    // `view.toml` sits beside `projects.toml`.
    let projects = config.file().with_file_name("projects.toml");
    let mut terminal = Terminal::new(TestBackend::new(200, 40)).expect("terminal");
    let mut input = Script(VecDeque::from_iter([Next::Key(k('4'))]));
    let raised = || Raised::NONE;
    let mut world = Live::new(&f.store, Actor::Human, Ok(projects), &raised);
    event_loop(&mut terminal, &mut input, &mut world, true).expect("quits");
    let shown = screen_of(&terminal);
    assert!(
        shown.contains("^ Home"),
        "ASCII icons from the file:\n{shown}"
    );
    assert!(shown.is_ascii(), "{shown}");
}

#[test]
fn the_page_fits_the_smallest_terminal_and_a_tall_one_with_every_row_in_order() {
    let f = seeded();
    let mut app = app_of(&f);
    press(&mut app, typed(&keys_to(Page::Preferences)));
    for (width, height) in [(80, 20), (120, 24), (200, 50)] {
        let shown = screen_of(&drawn(&app, width, height, true));
        let mut last = 0;
        for word in [
            "THEME",
            "Ember",
            "Arc",
            "Quench",
            "Patina",
            "Temper",
            "Iron",
            "HOME PAGE",
            "Motion",
            "Forge background",
            "DISPLAY",
            "Icons",
        ] {
            let at = shown
                .lines()
                .position(|line| line.contains(word))
                .unwrap_or_else(|| panic!("{word} at {width}x{height}:\n{shown}"));
            assert!(at >= last, "{word} at {width}x{height}:\n{shown}");
            last = at;
        }
    }
}
