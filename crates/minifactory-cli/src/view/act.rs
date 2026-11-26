//! What the view can do to an item: one act, as a value (DEC-0028).

use anyhow::Result;
use minifactory_model::Resolution;
use minifactory_store::Store;

use crate::actor::Actor;
use crate::failure::Failure;
use crate::output::Output;

/// One act on one item, with the text it needs. It is the act of an existing command: the
/// view shows [`Act::command`] before it runs, and [`Act::run`] calls the function that
/// command calls.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Act {
    Answer { id: String, text: String },
    Ready { id: String },
    Accept { id: String },
    Reject { id: String },
    Release { id: String },
    Resolve { id: String, resolution: Resolution },
    Hold { id: String, reason: String },
}

/// The command a hold gives to undo it: the same one `release` is.
pub fn release_command(id: &str) -> String {
    format!("minifactory mission release {id}")
}

/// `text` as one shell word, so the line shown can be pasted and means the same.
fn quoted(text: &str) -> String {
    let mut word = String::from("\"");
    for c in text.chars() {
        if matches!(c, '"' | '\\' | '$' | '`') {
            word.push('\\');
        }
        word.push(c);
    }
    word.push('"');
    word
}

impl Act {
    /// The command line this act is equal to.
    pub fn command(&self) -> String {
        match self {
            Self::Answer { id, text } => {
                format!("minifactory question answer {id} {}", quoted(text))
            }
            Self::Ready { id } => format!("minifactory mission ready {id}"),
            Self::Accept { id } => format!("minifactory decision accept {id}"),
            Self::Reject { id } => format!("minifactory decision reject {id}"),
            Self::Release { id } => release_command(id),
            Self::Resolve { id, resolution } => {
                format!("minifactory mission resolve {id} {resolution}")
            }
            Self::Hold { id, reason } => format!(
                "minifactory mission hold {id} {} --next {}",
                quoted(reason),
                quoted(&release_command(id))
            ),
        }
    }

    /// Carries the act out as `actor`, through the function its command calls, so the
    /// gate, the checks and the record are the command's.
    pub fn run(&self, store: &Store, actor: Actor) -> Result<Output> {
        match self {
            Self::Answer { id, text } => crate::question::answer_in(store, actor, id, text),
            Self::Ready { id } => crate::mission::ready_in(store, actor, id),
            Self::Accept { id } => crate::decision::accept_in(store, actor, id),
            Self::Reject { id } => crate::decision::reject_in(store, actor, id),
            Self::Release { id } => crate::mission::release_in(store, actor, id),
            Self::Resolve { id, resolution } => {
                crate::mission::resolve_in(store, actor, id, *resolution)
            }
            Self::Hold { id, reason } => {
                crate::mission::hold_in(store, actor, id, reason, &release_command(id))
            }
        }
    }
}

/// The line the view shows for a result: the first line of the command's output, or the
/// error and its cause on one line.
pub fn result_line(result: &Result<Output>) -> String {
    match result {
        Ok(output) => output.text().lines().next().unwrap_or("done").to_owned(),
        Err(err) => Failure::from_error(err).to_string(),
    }
}
