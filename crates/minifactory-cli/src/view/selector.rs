//! The project selector of DEC-0060: the repository the view started in and the projects
//! of `projects.toml`, and the store the view reads now.

use std::path::PathBuf;

use minifactory_model::Timestamp;
use minifactory_store::Store;

use crate::failure::Failure;
use crate::overview::model::{open, read_all};
use crate::overview::projects::{self, Project};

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
    /// Where `projects.toml` is, or why it has no place: the other files of the view sit
    /// beside it.
    pub fn file(&self) -> &Result<PathBuf, String> {
        &self.file
    }

    pub fn store(&self) -> &Store {
        self.other.as_ref().map_or(self.home, |(_, store)| store)
    }

    /// Whether a project other than the starting repository is open.
    pub fn viewing(&self) -> bool {
        self.other.is_some()
    }

    /// The list the selector shows: the starting repository first, then each project of
    /// `projects.toml` as the overview reads it, with the error of one that cannot be
    /// opened. Without a usable file one line says where it goes.
    pub fn list(&self, now: Timestamp) -> ProjectList {
        let path = self
            .home
            .workdir()
            .unwrap_or_else(|| self.home.common_dir())
            .to_path_buf();
        let name = path.file_name().map_or_else(
            || path.display().to_string(),
            |name| name.to_string_lossy().into_owned(),
        );
        let mut choices = vec![Choice {
            name,
            path,
            home: true,
            error: None,
        }];
        let note = match &self.file {
            Err(why) => Some(format!("cannot place {}: {why}", projects::FILE)),
            Ok(file) => match projects::load(file) {
                Ok(projects) => {
                    choices.extend(read_all(&projects, now).into_iter().map(|line| Choice {
                        name: line.name,
                        path: line.path,
                        home: false,
                        error: line.state.err(),
                    }));
                    None
                }
                Err(_) if !file.exists() => Some(format!(
                    "no {}: create {} to list other projects",
                    projects::FILE,
                    file.display()
                )),
                Err(failure) => Some(failure.to_string()),
            },
        };
        ProjectList { choices, note }
    }

    /// Opens `choice`, or returns to the starting repository. A project that cannot be
    /// opened leaves what was open as it was.
    pub fn switch(&mut self, choice: &Choice) -> Result<(), Failure> {
        if choice.home {
            self.other = None;
            return Ok(());
        }
        if let Some(error) = &choice.error {
            return Err(Failure::new(
                format!("cannot open {}", choice.name),
                error,
                None,
            ));
        }
        let project = Project {
            name: choice.name.clone(),
            path: choice.path.clone(),
        };
        let store = open(&project)?;
        self.other = Some((choice.clone(), store));
        Ok(())
    }

    /// Back to the starting repository.
    pub fn go_home(&mut self) {
        self.other = None;
    }
}
