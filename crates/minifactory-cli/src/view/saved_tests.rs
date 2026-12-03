//! MIS-0103 milestone 3: `views.toml`, on a temporary configuration directory and on stores
//! made as the other tests of the view make them.

use std::collections::VecDeque;
use std::ffi::OsStr;
use std::path::PathBuf;

use crossterm::event::{KeyCode, KeyEvent};
use minifactory_model::Timestamp;
use ratatui::Terminal;
use ratatui::backend::TestBackend;

use super::act::Act;
use super::act_tests::{Seen, k, typed};
use super::app::App;
use super::ledger_tests::ledger;
use super::look::Look;
use super::model::{Snapshot, read};
use super::saved::{FILE, SavedViews, parse, render};
use super::screen_tests::{Script, key, screen_of};
use super::selector::Choice;
use super::shell_tests::render as drawn;
use super::tests::Fixture;
use super::views::{Field, Filter, View, ViewPage};
use super::{Next, World, event_loop};
use crate::actor::Actor;
use crate::failure::Failure;
use crate::output::Output;
use crate::overview::projects::location_of;
use crate::run::{ConfigVars, Platform, config_location};

/// Where `views.toml` is, as the view places it.
fn location(platform: Platform, vars: &ConfigVars<'_>) -> Result<PathBuf, String> {
    location_of(platform, vars, FILE)
}
use crate::session::Raised;

/// A configuration directory: `views.toml` goes in its `minifactory` folder.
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

    fn saved(&self) -> SavedViews {
        SavedViews::open(Ok(self.file()), None)
    }
}

fn app_with(f: &Fixture, saved: SavedViews) -> App {
    App::new(read(&f.store, f.now).expect("reads"))
        .with_look(Look::still())
        .with_saved(saved)
}

fn press(app: &mut App, keys: Vec<KeyEvent>) {
    for event in keys {
        app.press(event);
    }
}

fn screen(app: &App) -> String {
    screen_of(&drawn(app, 200, 40, false))
}

/// `n`, a name, the second value of the Decisions page checked (`accepted`), Enter.
fn new_accepted(name: &str) -> Vec<KeyEvent> {
    let mut keys = typed("n");
    keys.extend(typed(name));
    keys.extend([key(KeyCode::Down), key(KeyCode::Down), k(' ')]);
    keys.push(key(KeyCode::Enter));
    keys
}

const MINE: &str = "[[views]]\npage = \"decisions\"\nname = \"Mine to read\"\nfilter = { state = [\"proposed\", \"accepted\"] }\n";

#[test]
fn n_a_name_and_a_checked_value_write_the_view_in_the_format_of_dec_0061() {
    let (f, config) = (ledger(), Config::new());
    let mut app = app_with(&f, config.saved());
    press(&mut app, typed("8"));
    press(&mut app, typed("n"));
    press(&mut app, typed("Mine to read"));
    // proposed, then accepted, in the order of the table, whichever is checked first.
    press(
        &mut app,
        vec![
            key(KeyCode::Down),
            key(KeyCode::Down),
            k(' '),
            key(KeyCode::Up),
            k(' '),
            key(KeyCode::Enter),
        ],
    );
    assert_eq!(config.text(), MINE);
    // The file holds nothing else of the work: no temporary file stays beside it.
    let beside: Vec<_> = std::fs::read_dir(config.file().parent().expect("folder"))
        .expect("listed")
        .map(|entry| entry.expect("entry").file_name())
        .collect();
    assert_eq!(beside, [OsStr::new(FILE)]);
}

#[test]
fn restarting_on_the_same_configuration_directory_shows_the_tab_again() {
    let (f, config) = (ledger(), Config::new());
    let mut app = app_with(&f, config.saved());
    press(&mut app, typed("8"));
    press(&mut app, new_accepted("Mine to read"));
    assert!(screen(&app).contains(" Mine to read 2 "));
    // A new start: the file is read again, and the tab is the sixth of Decisions.
    let mut again = app_with(&f, config.saved());
    press(&mut again, typed("8"));
    let shown = screen(&again);
    assert!(shown.contains(" Mine to read 2 "), "{shown}");
    assert!(
        shown.contains(" Rejected 1 "),
        "the defaults are there: {shown}"
    );
    assert_eq!(again.views_of(ViewPage::Decisions).len(), 6);
    assert!(again.views_of(ViewPage::Decisions)[5].own);
    // A save from that start keeps the first view and adds the second.
    press(&mut again, new_accepted("Second"));
    let mut third = app_with(&f, config.saved());
    assert_eq!(third.views_of(ViewPage::Decisions).len(), 7);
    press(&mut third, typed("8"));
}

#[test]
fn e_and_d_change_the_file_and_a_default_changes_nothing() {
    let (f, config) = (ledger(), Config::new());
    let mut app = app_with(&f, config.saved());
    press(&mut app, typed("8"));
    // `e` on Accepted keeps its copy in the file; the default is not in it.
    press(&mut app, typed("]e"));
    press(&mut app, vec![key(KeyCode::Enter)]);
    assert_eq!(
        config.text(),
        "[[views]]\npage = \"decisions\"\nname = \"Accepted copy\"\nfilter = { state = [\"accepted\"] }\n"
    );
    // `d` on the copy takes it out of the file, which stays and holds no view.
    press(&mut app, typed("d"));
    assert!(screen(&app).contains("view Accepted copy deleted"));
    assert_eq!(config.text(), "");
    assert!(config.saved().own(ViewPage::Decisions).is_empty());
}

#[test]
fn d_on_a_default_and_a_refused_name_write_nothing_and_create_no_file() {
    let (f, config) = (ledger(), Config::new());
    let mut app = app_with(&f, config.saved());
    press(&mut app, typed("8d"));
    assert!(
        screen(&app).contains("a default view cannot be deleted: e makes an editable copy"),
        "{}",
        screen(&app)
    );
    // An empty name, and the name of a default view, are refused on the card.
    press(&mut app, typed("n"));
    press(&mut app, vec![key(KeyCode::Enter)]);
    press(&mut app, typed("Pending"));
    press(&mut app, vec![key(KeyCode::Enter)]);
    assert!(app.editor.is_some());
    press(&mut app, vec![key(KeyCode::Esc)]);
    assert!(!config.file().exists());
    assert!(!config.file().parent().expect("folder").exists());
}

#[test]
fn without_a_file_the_view_starts_with_the_defaults_and_creates_none_until_a_save() {
    let (f, config) = (ledger(), Config::new());
    let saved = config.saved();
    assert_eq!(saved.refusal(), None);
    assert_eq!(saved.note(), None);
    let mut app = app_with(&f, saved);
    for page in ["3", "4", "5", "6", "7", "8", "9"] {
        press(&mut app, typed(page));
        press(&mut app, typed("]["));
        assert!(screen(&app).contains(" All "), "{page}");
    }
    assert_eq!(app.views_of(ViewPage::Missions).len(), 5);
    assert!(!config.file().exists());
    assert!(!config.file().parent().expect("folder").exists());
    // The first save makes the folder and the file.
    press(&mut app, typed("8"));
    press(&mut app, new_accepted("Mine to read"));
    assert!(config.file().exists());
}

/// A refusal of `n`, `e` and `d` with one line, and a file that is as it was.
fn assert_refused(app: &mut App, config: &Config, before: Option<&str>) {
    for (keys, what) in [("n", "n"), ("e", "e"), ("d", "d")] {
        press(app, typed("8"));
        press(app, typed(keys));
        assert!(app.editor.is_none(), "{what}");
        let shown = screen(app);
        let line = shown.lines().last().expect("a last line").trim().to_owned();
        assert!(line.starts_with("cannot change views"), "{what}: {line}");
        assert_eq!(
            shown.matches("cannot change views").count(),
            1,
            "{what}: one line\n{shown}"
        );
        let now = config.file().exists().then(|| config.text());
        assert_eq!(now.as_deref(), before, "{what}");
    }
}

#[test]
fn read_only_refuses_n_e_and_d_with_one_line_and_moving_between_views_still_works() {
    let (f, config) = (ledger(), Config::new());
    config.put(MINE);
    let mut app = app_with(&f, config.saved()).read_only();
    // The human's own view is shown, and the views can be moved between.
    press(&mut app, typed("8"));
    press(&mut app, typed("["));
    assert!(screen(&app).contains(" Mine to read "));
    assert_eq!(app.current_index(ViewPage::Decisions), 5);
    assert_refused(&mut app, &config, Some(MINE));
    // `d` on the view of the human's is refused too: it is still there.
    press(&mut app, typed("d"));
    assert_eq!(app.views_of(ViewPage::Decisions).len(), 6);
    assert!(screen(&app).contains("--read-only"), "{}", screen(&app));
    // And with no file at all, none is created.
    let empty = Config::new();
    let mut app = app_with(&f, empty.saved()).read_only();
    assert_refused(&mut app, &empty, None);
    assert!(!empty.file().parent().expect("folder").exists());
}

#[test]
fn a_project_opened_from_the_selector_refuses_n_e_and_d_and_still_moves_between_views() {
    let (f, config) = (ledger(), Config::new());
    config.put(MINE);
    let other = ledger();
    let mut app = app_with(&f, config.saved());
    let choice = Choice {
        name: "other".to_owned(),
        path: other.path().to_path_buf(),
        home: false,
        error: None,
    };
    let snapshot: Snapshot = read(&other.store, other.now).expect("reads");
    app.switched(snapshot, &choice);
    press(&mut app, typed("8"));
    press(&mut app, typed("]]]]]"));
    assert_eq!(app.current_index(ViewPage::Decisions), 5);
    assert_refused(&mut app, &config, Some(MINE));
    assert!(screen(&app).contains("selector"), "{}", screen(&app));
}

#[test]
fn with_the_configuration_inside_the_working_tree_nothing_is_read_or_written() {
    let f = ledger();
    // `XDG_CONFIG_HOME` is a folder of the repository: a session could write there.
    let inside = f.path().join("xdg");
    let config = f.path().join("xdg").join("minifactory").join(FILE);
    std::fs::create_dir_all(config.parent().expect("folder")).expect("folder");
    std::fs::write(&config, MINE).expect("planted");
    let vars = ConfigVars {
        xdg_config_home: Some(inside.as_os_str()),
        ..ConfigVars::default()
    };
    let file = location(Platform::Unix, &vars);
    assert_eq!(file.as_deref(), Ok(config.as_path()));
    let saved = SavedViews::open(file, Some(&f.store));
    let mut app = app_with(&f, saved);
    press(&mut app, typed("8"));
    // The planted view is not shown, and the status line says why.
    let shown = screen(&app);
    assert!(!shown.contains("Mine to read"), "{shown}");
    assert!(shown.contains("inside") && shown.contains(FILE), "{shown}");
    assert!(
        !shown.contains("TOML"),
        "the file was not even read: {shown}"
    );
    assert_eq!(app.views_of(ViewPage::Decisions).len(), 5);
    let before = std::fs::read(&config).expect("read");
    for keys in ["n", "e", "d"] {
        press(&mut app, typed(keys));
        assert!(app.editor.is_none());
        let line = screen(&app)
            .lines()
            .last()
            .expect("a line")
            .trim()
            .to_owned();
        assert!(
            line.contains("inside") && line.contains(FILE),
            "{keys}: {line}"
        );
    }
    assert_eq!(std::fs::read(&config).expect("read"), before);
    // Moving between views works.
    press(&mut app, typed("]"));
    assert_eq!(app.current_index(ViewPage::Decisions), 1);
    // Outside the working tree the same file is read and written.
    let outside = Config::new();
    outside.put(MINE);
    let saved = SavedViews::open(Ok(outside.file()), Some(&f.store));
    assert_eq!(saved.own(ViewPage::Decisions).len(), 1);
    assert_eq!(saved.refusal(), None);
}

#[test]
fn a_file_that_does_not_parse_or_names_something_unknown_is_refused_whole() {
    let f = ledger();
    // Each file, and the words the status line must hold about the first entry at fault.
    let cases: [(&str, &str, &[&str]); 9] = [
        (
            "page",
            "[[views]]\npage = \"nope\"\nname = \"A\"\n",
            &["view 1", "unknown page", "nope"],
        ),
        ("TOML", "[[views]\npage = ", &["not valid TOML"]),
        (
            "field",
            "[[views]]\npage = \"decisions\"\nname = \"A\"\nfilter = { lane = [\"light\"] }\n",
            &["view 1", "unknown field", "lane"],
        ),
        (
            "value",
            "[[views]]\npage = \"decisions\"\nname = \"A\"\n\n[[views]]\npage = \"decisions\"\nname = \"B\"\nfilter = { state = [\"open\"] }\n",
            &["view 2", "unknown value", "open"],
        ),
        ("key", "colour = \"red\"\n", &["unknown key", "colour"]),
        (
            "entry key",
            "[[views]]\npage = \"decisions\"\nname = \"A\"\nsort = \"id\"\n",
            &["view 1", "unknown key", "sort"],
        ),
        (
            "name",
            "[[views]]\npage = \"decisions\"\nname = \"  \"\n",
            &["view 1", "name is empty"],
        ),
        (
            "no name",
            "[[views]]\npage = \"decisions\"\n",
            &["view 1", "name is required"],
        ),
        (
            "set",
            "[[views]]\npage = \"decisions\"\nname = \"A\"\nfilter = { state = \"proposed\" }\n",
            &["view 1", "array of strings"],
        ),
    ];
    for (name, text, words) in cases {
        let config = Config::new();
        config.put(text);
        let saved = config.saved();
        assert!(saved.own(ViewPage::Decisions).is_empty(), "{name}");
        let note = saved.note().unwrap_or_else(|| panic!("{name}: no note"));
        assert!(note.contains(FILE), "{name}: {note}");
        for word in words {
            assert!(note.contains(word), "{name}: {word} in {note}");
        }
        assert_eq!(saved.refusal(), Some(note), "{name}");
        // The defaults show, the status line names the file, and a save is refused with
        // the same line, leaving the file byte for byte as it was.
        let mut app = app_with(&f, saved);
        press(&mut app, typed("8"));
        let shown = screen(&app);
        assert!(shown.contains(" Rejected 1 "), "{name}:\n{shown}");
        let status = shown.lines().last().expect("a line");
        assert!(
            status.contains(FILE) && status.contains(words[0]),
            "{name}: {status}"
        );
        let before = std::fs::read(config.file()).expect("read");
        for keys in ["n", "e", "d"] {
            press(&mut app, typed(keys));
            assert!(app.editor.is_none(), "{name} {keys}");
            let line = screen(&app)
                .lines()
                .last()
                .expect("a line")
                .trim()
                .to_owned();
            assert!(
                line.contains(FILE) && line.contains(words[0]),
                "{name} {keys}: {line}"
            );
        }
        assert_eq!(
            std::fs::read(config.file()).expect("read"),
            before,
            "{name}"
        );
    }
}

#[test]
fn a_file_that_cannot_be_read_is_refused_and_a_missing_one_is_not() {
    let config = Config::new();
    // A folder where the file should be: it is there, and cannot be read as a file.
    std::fs::create_dir_all(config.file()).expect("a folder");
    let saved = config.saved();
    assert!(saved.refusal().is_some_and(|line| line.contains(FILE)));
    let missing = Config::new();
    assert_eq!(missing.saved().refusal(), None);
}

#[test]
fn a_location_that_cannot_be_placed_refuses_n_e_and_d_and_says_so() {
    let f = ledger();
    let saved = SavedViews::open(Err("HOME is not set".to_owned()), Some(&f.store));
    assert!(saved.own(ViewPage::Missions).is_empty());
    let note = saved.note().expect("a note");
    assert!(
        note.contains(FILE) && note.contains("HOME is not set"),
        "{note}"
    );
    let mut app = app_with(&f, saved);
    press(&mut app, typed("4n"));
    assert!(app.editor.is_none());
    assert!(screen(&app).contains("HOME is not set"));
}

#[test]
fn views_toml_is_placed_beside_agent_toml_on_each_system() {
    let os = |text: &'static str| Some(OsStr::new(text));
    let cases = [
        (
            Platform::Unix,
            ConfigVars {
                xdg_config_home: os("/x/config"),
                home: os("/home/me"),
                appdata: None,
            },
            "/x/config/minifactory/views.toml",
        ),
        (
            Platform::Unix,
            ConfigVars {
                xdg_config_home: None,
                home: os("/home/me"),
                appdata: None,
            },
            "/home/me/.config/minifactory/views.toml",
        ),
        (
            Platform::Windows,
            ConfigVars {
                xdg_config_home: None,
                home: None,
                appdata: os("C:\\Users\\me\\AppData\\Roaming"),
            },
            "C:\\Users\\me\\AppData\\Roaming\\minifactory\\views.toml",
        ),
        (
            Platform::Windows,
            ConfigVars {
                xdg_config_home: None,
                home: None,
                appdata: os("C:\\Users\\me\\AppData\\Roaming\\"),
            },
            "C:\\Users\\me\\AppData\\Roaming\\minifactory\\views.toml",
        ),
    ];
    for (platform, vars, expected) in cases {
        let found = location(platform, &vars).expect("placed");
        assert_eq!(found, PathBuf::from(expected), "{platform:?}");
        // The same folder as `agent.toml`, found by the same function.
        let agent = config_location(platform, &vars).expect("placed");
        let (a, v) = (agent.to_string_lossy(), found.to_string_lossy());
        assert_eq!(
            a.trim_end_matches("agent.toml"),
            v.trim_end_matches("views.toml"),
            "{platform:?}"
        );
    }
    // Where agent.toml cannot be placed, neither can views.toml.
    assert!(location(Platform::Unix, &ConfigVars::default()).is_err());
    assert!(location(Platform::Windows, &ConfigVars::default()).is_err());
}

#[test]
fn the_file_is_written_whole_with_names_quoted_and_read_back_as_it_was() {
    let own = std::collections::BTreeMap::from([
        (
            ViewPage::Missions,
            vec![
                View::own(
                    "Light \"hard\" ones \\ done",
                    Filter::of(&[
                        (Field::State, &["done", "ready"]),
                        (Field::Difficulty, &["high"]),
                    ]),
                ),
                View::own("Everything", Filter::default()),
            ],
        ),
        (
            ViewPage::Notes,
            vec![View::own(
                "Raised alerts",
                Filter::of(&[(Field::Type, &["alert"]), (Field::Status, &["raised"])]),
            )],
        ),
    ]);
    let text = render(&own);
    // The fields and values are in the order of the table, not of the sets.
    assert!(
        text.contains("filter = { state = [\"ready\", \"done\"], difficulty = [\"high\"] }"),
        "{text}"
    );
    assert!(text.contains("filter = {}"), "{text}");
    assert_eq!(parse(&text).expect("parses"), own);
    // Pages come in the order of the sidebar.
    assert!(text.find("missions").expect("a page") < text.find("notes").expect("a page"));
    assert_eq!(parse("").expect("empty"), std::collections::BTreeMap::new());
    assert_eq!(render(&std::collections::BTreeMap::new()), "");
}

#[test]
fn a_save_that_cannot_be_written_leaves_the_views_and_the_folder_as_they_were() {
    let (f, config) = (ledger(), Config::new());
    config.put(MINE);
    let mut app = app_with(&f, config.saved());
    // The rename fails over a folder: the temporary file is removed and nothing changes.
    std::fs::remove_file(config.file()).expect("removed");
    std::fs::create_dir_all(config.file()).expect("a folder");
    press(&mut app, typed("8"));
    press(&mut app, new_accepted("Another"));
    assert!(app.editor.is_some(), "the card stays open with the reason");
    let error = app.editor.as_ref().and_then(|editor| editor.error.clone());
    assert!(error.is_some_and(|line| line.contains(FILE)));
    assert_eq!(app.views_of(ViewPage::Decisions).len(), 6);
    let beside: Vec<_> = std::fs::read_dir(config.file().parent().expect("folder"))
        .expect("listed")
        .map(|entry| entry.expect("entry").file_name())
        .collect();
    assert_eq!(beside, [OsStr::new(FILE)], "no temporary file is left");
}

/// The world of `Seen` with the views of the test.
struct Viewing<'a> {
    seen: Seen<'a>,
    saved: Option<SavedViews>,
}

impl World for Viewing<'_> {
    fn read(&mut self, now: Timestamp) -> Result<Snapshot, Failure> {
        self.seen.read(now)
    }

    fn carry(&mut self, act: &Act) -> anyhow::Result<Output> {
        self.seen.carry(act)
    }

    fn raised(&self) -> Raised {
        self.seen.raised()
    }

    fn saved_views(&mut self, _snapshot: &Snapshot) -> SavedViews {
        self.saved.take().expect("asked once, at the start")
    }

    fn settings(&mut self, snapshot: &Snapshot) -> super::settings::Settings {
        self.seen.settings(snapshot)
    }
}

#[test]
fn the_loop_asks_its_world_for_the_views_once_and_a_save_through_it_writes_the_file() {
    let (f, config) = (ledger(), Config::new());
    config.put(MINE);
    let mut keys = typed("8");
    keys.extend(new_accepted("Second"));
    keys.extend(typed("q"));
    let mut terminal = Terminal::new(TestBackend::new(200, 40)).expect("terminal");
    let mut input = Script(VecDeque::from(
        keys.into_iter().map(Next::Key).collect::<Vec<_>>(),
    ));
    let mut world = Viewing {
        seen: Seen {
            f: &f,
            actor: Actor::Human,
            raised: Raised::NONE,
            after_carry: Raised::NONE,
        },
        saved: Some(config.saved()),
    };
    event_loop(&mut terminal, &mut input, &mut world, false).expect("quits");
    let shown = screen_of(&terminal);
    assert!(
        shown.contains(" Mine to read ") && shown.contains(" Second "),
        "{shown}"
    );
    let saved = config.saved();
    let names: Vec<&str> = saved
        .own(ViewPage::Decisions)
        .iter()
        .map(|view| view.name.as_str())
        .collect();
    assert_eq!(names, ["Mine to read", "Second"]);
}

#[test]
fn a_file_with_page_notes_and_a_level_is_read_and_one_with_notebooks_is_read_as_notes() {
    let new =
        "[[views]]\npage = \"notes\"\nname = \"Critical\"\nfilter = { level = [\"critical\"] }\n";
    let own = parse(new).expect("parses");
    let views = own.get(&ViewPage::Notes).expect("a view of Notes");
    assert_eq!(views.len(), 1);
    assert_eq!(
        views[0].filter,
        Filter::of(&[(Field::Level, &["critical"])])
    );
    // The word the first version wrote still names the page, and is never written again.
    let old = new.replace("page = \"notes\"", "page = \"notebooks\"");
    assert_eq!(parse(&old).expect("parses"), own);
    let text = render(&own);
    assert!(text.contains("page = \"notes\""), "{text}");
    assert!(!text.contains("notebooks"), "{text}");
}

#[test]
fn a_save_rewrites_a_notebooks_page_as_notes_and_a_level_value_of_another_field_is_refused() {
    let (f, config) = (ledger(), Config::new());
    config.put(
        "[[views]]\npage = \"notebooks\"\nname = \"Alerts\"\nfilter = { type = [\"alert\"] }\n",
    );
    let mut app = app_with(&f, config.saved());
    assert_eq!(app.saved.own(ViewPage::Notes).len(), 1);
    press(&mut app, typed("7"));
    press(&mut app, typed("n"));
    press(&mut app, typed("Second"));
    press(&mut app, vec![key(KeyCode::Enter)]);
    let text = config.text();
    assert!(text.contains("page = \"notes\""), "{text}");
    assert!(!text.contains("notebooks"), "{text}");
    assert_eq!(text.matches("[[views]]").count(), 2, "{text}");

    // `high` is a severity and a priority, not a level.
    let bad = "[[views]]\npage = \"notes\"\nname = \"A\"\nfilter = { level = [\"high\"] }\n";
    let why = parse(bad).expect_err("refused whole");
    for word in [
        "view 1",
        "unknown value",
        "high",
        "level",
        "warning",
        "critical",
    ] {
        assert!(why.contains(word), "{word}: {why}");
    }
}
