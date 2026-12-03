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
    Activate { id: String },
    Finish { id: String },
    AbandonInitiative { id: String },
    Acknowledge { id: String },
    AcceptRisk { id: String },
    Close { id: String },
    AbandonMission { id: String },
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
                format!("minifactory answer {id} {}", quoted(text))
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
            Self::Activate { id } => format!("minifactory initiative activate {id}"),
            Self::Finish { id } => format!("minifactory initiative done {id}"),
            Self::AbandonInitiative { id } => format!("minifactory initiative abandon {id}"),
            Self::Acknowledge { id } => format!("minifactory note acknowledge {id}"),
            Self::AcceptRisk { id } => format!("minifactory note accept {id}"),
            Self::Close { id } => format!("minifactory note close {id}"),
            Self::AbandonMission { id } => format!("minifactory mission abandon {id}"),
        }
    }

    /// Carries the act out as `actor`, through the function its command calls, so the
    /// gate, the checks and the record are the command's, and the command's own line that
    /// says what was not sent, read on the store the act ran on.
    pub fn run(&self, store: &Store, actor: Actor) -> Result<Output> {
        self.carried(store, actor)
            .map(|output| crate::sync::unsent_in(output, store))
    }

    fn carried(&self, store: &Store, actor: Actor) -> Result<Output> {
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
            Self::Activate { id } => crate::initiative::activate_in(store, actor, id),
            Self::Finish { id } => crate::initiative::done_in(store, actor, id),
            Self::AbandonInitiative { id } => crate::initiative::abandon_in(store, actor, id),
            Self::Acknowledge { id } => crate::note::acknowledge_in(store, actor, id),
            Self::AcceptRisk { id } => crate::note::accept_in(store, actor, id),
            Self::Close { id } => crate::note::close_in(store, actor, id),
            Self::AbandonMission { id } => crate::mission::abandon_in(store, actor, id),
        }
    }
}

/// The lines the view shows for a result: every line of the command's output in order,
/// then each warning, or the error and its cause on one line.
pub fn result_lines(result: &Result<Output>) -> Vec<String> {
    match result {
        Ok(output) => output
            .text()
            .lines()
            .map(str::to_owned)
            .chain(
                output
                    .warnings()
                    .iter()
                    .map(|warning| format!("warning: {warning}")),
            )
            .collect(),
        Err(err) => vec![Failure::from_error(err).to_string()],
    }
}
