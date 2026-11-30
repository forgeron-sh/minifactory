//! One reading of every project of the list, each on its own.

use std::path::PathBuf;

use minifactory_model::Timestamp;
use minifactory_store::Store;
use serde_json::{Value, json};

use crate::failure::Failure;

use super::projects::Project;

/// What one readable project holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Counts {
    pub running: usize,
    pub waiting: usize,
    pub queued: usize,
    pub strays: usize,
}

/// One project, read: its counts, or the error that stopped the reading, on one line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub name: String,
    pub path: PathBuf,
    pub state: Result<Counts, String>,
}

impl Line {
    /// The line as the screen and the printed form show it.
    pub fn text(&self) -> String {
        let path = self.path.display();
        match &self.state {
            Ok(counts) => {
                let strays = if counts.strays > 0 {
                    format!("  strays {}", counts.strays)
                } else {
                    String::new()
                };
                format!(
                    "{}  running {}  waiting {}  queued {}{strays}  {path}",
                    self.name, counts.running, counts.waiting, counts.queued
                )
            }
            Err(error) => format!("{}  unreadable: {error}  {path}", self.name),
        }
    }

    /// The plain form: `project <name> running R waiting W queued Q strays S <path>`, the
    /// path last; an unreadable project is `project <name> unreadable <path>` and an
    /// `error` line.
    pub fn plain(&self) -> Vec<String> {
        let path = self.path.display();
        match &self.state {
            Ok(counts) => vec![format!(
                "project {} running {} waiting {} queued {} strays {} {path}",
                crate::ui::token(&self.name),
                counts.running,
                counts.waiting,
                counts.queued,
                counts.strays
            )],
            Err(error) => vec![
                format!("project {} unreadable {path}", crate::ui::token(&self.name)),
                format!("error {error}"),
            ],
        }
    }

    /// The human form, the name padded to `width`: the counts with their glyphs, the path
    /// dimmed.
    pub fn human(&self, width: usize) -> Vec<String> {
        use crate::ui::{Tone, paint};
        let path = paint(Tone::Dim, &self.path.display().to_string());
        match &self.state {
            Ok(counts) => {
                let strays = if counts.strays > 0 {
                    format!("  ! {} strays", counts.strays)
                } else {
                    String::new()
                };
                vec![format!(
                    "{:<width$}  {}  {}  {} queued{strays}  {path}",
                    self.name,
                    paint(Tone::Warning, &format!("● {} running", counts.running)),
                    format!("{} {} waiting", crate::ui::waits(), counts.waiting),
                    counts.queued
                )]
            }
            Err(error) => vec![
                format!(
                    "{:<width$}  {}  {path}",
                    self.name,
                    crate::ui::fail("unreadable")
                ),
                crate::ui::note(error),
            ],
        }
    }

    pub fn json(&self) -> Value {
        let counts = self.state.as_ref().ok();
        json!({
            "name": self.name,
            "path": self.path.display().to_string(),
            "running": counts.map(|counts| counts.running),
            "waiting": counts.map(|counts| counts.waiting),
            "queued": counts.map(|counts| counts.queued),
            "strays": counts.map(|counts| counts.strays),
            "error": self.state.as_ref().err(),
        })
    }
}

/// Reads every project of `projects` at the clock `now`, in order.
pub fn read_all(projects: &[Project], now: Timestamp) -> Vec<Line> {
    projects
        .iter()
        .map(|project| Line {
            name: project.name.clone(),
            path: project.path.clone(),
            state: counts_of(project, now).map_err(|failure| failure.to_string()),
        })
        .collect()
}

/// Opens the store of `project` from its path, as `view` opens the one of the current
/// directory, and reads it with the view's own function.
pub fn open(project: &Project) -> Result<Store, Failure> {
    if !project.path.is_dir() {
        let why = if project.path.exists() {
            "the path is not a directory"
        } else {
            "the path does not exist"
        };
        return Err(Failure::new("cannot open the project", why, None));
    }
    Store::discover(&project.path)
        .map_err(|err| Failure::store("cannot open the git repository", &err))
}

fn counts_of(project: &Project, now: Timestamp) -> Result<Counts, Failure> {
    let store = open(project)?;
    let snapshot = crate::view::model::read(&store, now)?;
    Ok(Counts {
        running: snapshot.running.len(),
        waiting: snapshot.waiting.len(),
        queued: snapshot.queued.len(),
        strays: snapshot.strays.len(),
    })
}
