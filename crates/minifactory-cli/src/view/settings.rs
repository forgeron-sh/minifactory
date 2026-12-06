//! The human's choices about how the view looks, kept per user in `view.toml` next to
//! `agent.toml` (DEC-0062): the theme, the icon set, the two switches of the home page, and
//! the layout of each page. Read at the start, written whole after each change, as
//! `views.toml` is (DEC-0061).

use std::path::PathBuf;

use crate::state::Store;
use toml::Value;

use super::icons::IconSet;
use super::look::Look;
use super::pages::Layout;
use super::saved::write_whole;
use super::theme::Theme;
use crate::overview::projects::path_of;

/// The file name, beside `agent.toml`.
pub const FILE: &str = "view.toml";

/// The location from this process's environment.
pub fn path() -> Result<PathBuf, String> {
    path_of(FILE).map_err(|failure| failure.to_string())
}

/// What the file holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Values {
    pub look: Look,
    pub missions: Layout,
    pub sessions: Layout,
    /// One layout for Tickets and the pages of its types.
    pub tickets: Layout,
}

impl Default for Values {
    fn default() -> Self {
        Self {
            look: Look::default(),
            missions: Layout::Board,
            sessions: Layout::Board,
            tickets: Layout::Board,
        }
    }
}

/// Why nothing is written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// The file was refused whole: every default applies, and no change is made, a layout
    /// included, so the human's file is never overwritten.
    File(String),
    /// The file cannot be placed, or is where a session could write it: a layout still
    /// switches for the session.
    Place(String),
}

impl Refusal {
    pub fn line(&self) -> &str {
        match self {
            Self::File(line) | Self::Place(line) => line,
        }
    }
}

/// The values, and what stops them being written.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Settings {
    /// Where the values are written; none when nothing can be.
    file: Option<PathBuf>,
    values: Values,
    refusal: Option<Refusal>,
    /// What the status line says all along: the file that was refused, or not read.
    note: Option<String>,
}

impl Settings {
    /// The defaults, and nowhere to write them.
    pub fn none() -> Self {
        Self {
            refusal: Some(Refusal::Place(format!(
                "cannot place {FILE}: no configuration directory here"
            ))),
            ..Self::default()
        }
    }

    /// Values that live in memory only, for a world of a test of the loop: never the
    /// human's own file.
    #[cfg(test)]
    pub fn in_memory() -> Self {
        Self::default()
    }

    /// The settings of the file at `file`, as they are read at the start. `store` is the
    /// repository the view opened: a file inside its working tree is neither read nor
    /// written, since a session could write it (DEC-0033).
    pub fn open(file: Result<PathBuf, String>, store: Option<&Store>) -> Self {
        let file = match file {
            Ok(file) => file,
            Err(why) => {
                return Self::refused(Refusal::Place(format!("cannot place {FILE}: {why}")));
            }
        };
        if let Some(store) = store
            && let Err(failure) = crate::run::refuse_inside_tree(
                store,
                &file,
                &format!("cannot use {}", file.display()),
            )
        {
            return Self::refused(Refusal::Place(failure.to_string()));
        }
        Self::read(file)
    }

    fn refused(refusal: Refusal) -> Self {
        Self {
            note: Some(refusal.line().to_owned()),
            refusal: Some(refusal),
            ..Self::default()
        }
    }

    fn read(file: PathBuf) -> Self {
        let what = format!("cannot use {}", file.display());
        match std::fs::read_to_string(&file) {
            Ok(text) => match parse(&text) {
                Ok(values) => Self {
                    file: Some(file),
                    values,
                    ..Self::default()
                },
                // Never rewritten: the file is the human's, and it is refused whole.
                Err(why) => Self::refused(Refusal::File(format!("{what}: {why}"))),
            },
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Self {
                file: Some(file),
                ..Self::default()
            },
            Err(err) => Self::refused(Refusal::File(format!("{what}: {err}"))),
        }
    }

    pub const fn values(&self) -> Values {
        self.values
    }

    /// Why nothing is written, when that is so.
    pub const fn refusal(&self) -> Option<&Refusal> {
        self.refusal.as_ref()
    }

    /// The line the status shows all along, when the file was refused or not read.
    pub fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }

    /// Keeps `values` and writes the file. Nothing changes when the write fails or when
    /// nothing may be written.
    pub fn save(&mut self, values: Values) -> Result<(), String> {
        if let Some(refusal) = &self.refusal {
            return Err(refusal.line().to_owned());
        }
        // With no file and no refusal the values live in memory only, as in a test.
        if let Some(file) = &self.file {
            write_whole(file, &render(&values))
                .map_err(|err| format!("cannot write {}: {err}", file.display()))?;
        }
        self.values = values;
        Ok(())
    }
}

/// The file's text for `values`, in DEC-0062's format.
pub fn render(values: &Values) -> String {
    let look = values.look;
    format!(
        "theme = \"{}\"\nmotion = {}\nbackdrop = {}\nicons = \"{}\"\n\n[layout]\nmissions = \"{}\"\nsessions = \"{}\"\ntickets = \"{}\"\n",
        look.theme.name(),
        look.motion,
        look.backdrop,
        look.icons.key(),
        values.missions.key(),
        values.sessions.key(),
        values.tickets.key(),
    )
}

const KEYS: [&str; 5] = ["theme", "motion", "backdrop", "icons", "layout"];
const LAYOUT_KEYS: [&str; 3] = ["missions", "sessions", "tickets"];

/// The values `text` holds, or why the whole file is refused: the first key at fault.
pub fn parse(text: &str) -> Result<Values, String> {
    let table: toml::Table = text
        .parse()
        .map_err(|err: toml::de::Error| format!("is not valid TOML: {err}"))?;
    if let Some(key) = table.keys().find(|key| !KEYS.contains(&key.as_str())) {
        return Err(format!(
            "unknown key {key:?}, the keys are {}",
            KEYS.join(", ")
        ));
    }
    let mut values = Values::default();
    if let Some(value) = table.get("theme") {
        let word = text_of("theme", value)?;
        values.look.theme = Theme::parse(word).ok_or_else(|| {
            let known: Vec<&str> = Theme::ALL.iter().map(|theme| theme.name()).collect();
            format!(
                "theme: unknown theme {word:?}, the themes are {}",
                known.join(", ")
            )
        })?;
    }
    for (key, slot) in [
        ("motion", &mut values.look.motion),
        ("backdrop", &mut values.look.backdrop),
    ] {
        match table.get(key) {
            None => {}
            Some(Value::Boolean(on)) => *slot = *on,
            Some(_) => return Err(format!("{key}: must be true or false")),
        }
    }
    if let Some(value) = table.get("icons") {
        let word = text_of("icons", value)?;
        values.look.icons = IconSet::parse(word).ok_or_else(|| {
            let known: Vec<&str> = IconSet::ALL.iter().map(|set| set.key()).collect();
            format!(
                "icons: unknown icon set {word:?}, the sets are {}",
                known.join(", ")
            )
        })?;
    }
    match table.get("layout") {
        None => {}
        Some(Value::Table(layout)) => {
            if let Some(key) = layout
                .keys()
                .find(|key| !LAYOUT_KEYS.contains(&key.as_str()))
            {
                return Err(format!(
                    "layout: unknown key {key:?}, the keys are {}",
                    LAYOUT_KEYS.join(", ")
                ));
            }
            for (key, slot) in [
                ("missions", &mut values.missions),
                ("sessions", &mut values.sessions),
                ("tickets", &mut values.tickets),
            ] {
                if let Some(value) = layout.get(key) {
                    let name = format!("layout.{key}");
                    let word = text_of(&name, value)?;
                    *slot = Layout::parse(word).ok_or_else(|| {
                        format!("{name}: unknown layout {word:?}, the layouts are board, list")
                    })?;
                }
            }
        }
        Some(_) => return Err("layout: must be a table".to_owned()),
    }
    Ok(values)
}

fn text_of<'a>(key: &str, value: &'a Value) -> Result<&'a str, String> {
    match value {
        Value::String(text) => Ok(text.as_str()),
        _ => Err(format!("{key}: must be a string")),
    }
}
