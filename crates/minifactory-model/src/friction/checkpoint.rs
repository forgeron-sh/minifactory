//! A checkpoint of the inspection (DEC-0091), declared in `rules/inspection/*.toml`:
//! the view it reads, where green and orange end, and what to recommend past them.

use serde::Deserialize;

/// Where each state ends, for a measure where less is better.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Thresholds {
    /// A value up to this is green.
    pub green: f64,
    /// A value above `green` and up to this is orange; above it, red.
    pub orange: f64,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Checkpoint {
    pub name: String,
    /// The view it reads, a name `events query` answers.
    pub view: String,
    pub thresholds: Thresholds,
    /// What to recommend when the state is not green.
    pub recommendation: String,
}

/// Why a checkpoint file is refused.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum CheckpointError {
    #[error("not a checkpoint: {cause}")]
    Malformed { cause: String },
    #[error("the {field} of a checkpoint cannot be empty")]
    Empty { field: &'static str },
    #[error("the thresholds must be numbers with green below orange, found {green} and {orange}")]
    Thresholds { green: f64, orange: f64 },
    #[error("the checkpoint {name} reads the view {view}, which does not exist")]
    UnknownView { name: String, view: String },
}

impl Checkpoint {
    /// Reads one file. Whether its view exists is `check_view`'s question: the model does
    /// no I/O and does not know the views of a warehouse.
    pub fn parse(text: &str) -> Result<Self, CheckpointError> {
        let checkpoint: Self = toml::from_str(text).map_err(|err| CheckpointError::Malformed {
            cause: err.message().to_owned(),
        })?;
        for (field, value) in [
            ("name", &checkpoint.name),
            ("view", &checkpoint.view),
            ("recommendation", &checkpoint.recommendation),
        ] {
            if value.trim().is_empty() {
                return Err(CheckpointError::Empty { field });
            }
        }
        let Thresholds { green, orange } = checkpoint.thresholds;
        if !(green.is_finite() && orange.is_finite() && green < orange) {
            return Err(CheckpointError::Thresholds { green, orange });
        }
        Ok(checkpoint)
    }

    /// Refuses a checkpoint whose view is not among `known`.
    pub fn check_view(&self, known: &[String]) -> Result<(), CheckpointError> {
        if known.contains(&self.view) {
            Ok(())
        } else {
            Err(CheckpointError::UnknownView {
                name: self.name.clone(),
                view: self.view.clone(),
            })
        }
    }
}
