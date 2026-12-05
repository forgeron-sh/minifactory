//! One reading of every project of the list, each on its own.

use std::path::PathBuf;

use crate::state::Store;
use minifactory_model::Timestamp;
use serde_json::{Value, json};

use crate::failure::Failure;

use super::projects::Project;

/// What one readable project holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Counts {
    pub running: usize,
    pub waiting: usize,
    pub queued: usize,
    pub done: usize,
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
    /// The pieces of the line on the screen, left to right: the name, the counts with
    /// their glyphs, the path. A piece in a tone is painted when colour is on.
    pub fn cells(&self) -> Vec<(String, Option<crate::ui::Tone>)> {
        use crate::ui::Tone;
        let path = (self.path.display().to_string(), Some(Tone::Dim));
        let name = (self.name.clone(), None);
        match &self.state {
            Ok(counts) => {
                let mut cells = vec![
                    name,
                    (
                        format!(
                            "{} {} running",
                            crate::ui::mark("running").0,
                            counts.running
                        ),
                        Some(Tone::Warning),
                    ),
                    (
                        format!("{} {} waiting", crate::ui::waits(), counts.waiting),
                        None,
                    ),
                    (format!("{} queued", counts.queued), None),
                    (format!("{} done", counts.done), None),
                ];
                if counts.strays > 0 {
                    cells.push((format!("! {} strays", counts.strays), Some(Tone::Warning)));
                }
                cells.push(path);
                cells
            }
            Err(error) => vec![
                name,
                (
                    format!("{} unreadable: {error}", crate::ui::mark("failed").0),
                    Some(Tone::Danger),
                ),
                path,
            ],
        }
    }

    /// The line as the screen shows it, its pieces two spaces apart, for the tests to
    /// compare as one string.
    #[cfg(test)]
    pub fn text(&self) -> String {
        self.cells()
            .into_iter()
            .map(|(text, _)| text)
            .collect::<Vec<_>>()
            .join("  ")
    }

    /// The plain form: `project <name> running R waiting W queued Q done D strays S <path>`, the
    /// path last; an unreadable project is `project <name> unreadable <path>` and an
    /// `error` line.
    pub fn plain(&self) -> Vec<String> {
        let path = self.path.display();
        match &self.state {
            Ok(counts) => vec![format!(
                "project {} running {} waiting {} queued {} done {} strays {} {path}",
                crate::ui::token(&self.name),
                counts.running,
                counts.waiting,
                counts.queued,
                counts.done,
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
                    "{:<width$}  {}  {}  {} queued  {} done{strays}  {path}",
                    self.name,
                    paint(Tone::Warning, &format!("● {} running", counts.running)),
                    format!("{} {} waiting", crate::ui::waits(), counts.waiting),
                    counts.queued,
                    counts.done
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

/// Opens every project on a sync thread of its own, its cache under `data`, so a line is
/// read from the cache and a delta tells when to read it again. A project that cannot be
/// opened keeps its error for its line.
pub fn open_live(projects: &[Project], data: &std::path::Path) -> Vec<Result<Store, Failure>> {
    projects
        .iter()
        .map(|project| {
            let store = open(project)?;
            let missions = store
                .list::<minifactory_model::MissionId>()
                .map(|listing| listing.ids)
                .unwrap_or_default();
            store
                .synced(data, crate::view::live::groups_of(missions))
                .map_err(|err| Failure::store("cannot follow the project", &err))
        })
        .collect()
}

/// Reads every project through the store [`open_live`] gave it.
pub fn read_with(
    projects: &[Project],
    stores: &[Result<Store, Failure>],
    now: Timestamp,
) -> Vec<Line> {
    projects
        .iter()
        .zip(stores)
        .map(|(project, store)| Line {
            name: project.name.clone(),
            path: project.path.clone(),
            state: match store {
                Ok(store) => counts_in(store, now).map_err(|failure| failure.to_string()),
                Err(failure) => Err(failure.to_string()),
            },
        })
        .collect()
}

fn counts_of(project: &Project, now: Timestamp) -> Result<Counts, Failure> {
    counts_in(&open(project)?, now)
}

fn counts_in(store: &Store, now: Timestamp) -> Result<Counts, Failure> {
    crate::view::live::widen(store);
    let snapshot = crate::view::model::read(store, now)?;
    Ok(Counts {
        running: snapshot.running_count(),
        waiting: crate::view::model::count(&snapshot, crate::view::model::Section::Waiting),
        queued: snapshot.queued.len(),
        done: crate::view::model::count(&snapshot, crate::view::model::Section::Done),
        strays: snapshot.strays.len(),
    })
}
