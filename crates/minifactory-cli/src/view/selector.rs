//! The project selector of DEC-0060: the repository the view started in and the projects
//! of `projects.toml`, and the store the view reads now.

use std::path::{Path, PathBuf};

use minifactory_model::Timestamp;
use minifactory_store::Store;

use crate::failure::Failure;

/// One line of the selector's list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice {
    pub name: String,
    pub path: PathBuf,
    /// The repository the view started in.
    pub home: bool,
    /// Why the project cannot be opened, when it cannot.
    pub error: Option<String>,
}

/// What the selector lists, and the one line it adds when `projects.toml` gives nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProjectList {
    pub choices: Vec<Choice>,
    pub note: Option<String>,
}

/// The store the view reads: the starting repository, or one project of the list, which is
/// only read.
pub struct Switcher<'a> {
    home: &'a Store,
    file: Result<PathBuf, String>,
    other: Option<(Choice, Store)>,
}

impl<'a> Switcher<'a> {
    pub fn new(home: &'a Store, file: Result<PathBuf, String>) -> Self {
        Self {
            home,
            file,
            other: None,
        }
    }

    /// The store being read now.
    pub fn store(&self) -> &Store {
        self.other.as_ref().map_or(self.home, |(_, store)| store)
    }

    /// Whether a project other than the starting repository is open.
    pub fn viewing(&self) -> bool {
        self.other.is_some()
    }

    /// The list the selector shows.
    pub fn list(&self, _now: Timestamp) -> ProjectList {
        let _ = (&self.file, Path::new(""));
        ProjectList::default()
    }

    /// Opens `choice`, or returns to the starting repository.
    pub fn switch(&mut self, _choice: &Choice) -> Result<(), Failure> {
        Err(Failure::new(
            "cannot open the project",
            "the selector is not built yet",
            None,
        ))
    }
}
