//! What the view can do to an item: one act, as a value (DEC-0028).

use anyhow::Result;
use minifactory_model::Resolution;
use minifactory_store::Store;

use crate::actor::Actor;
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

impl Act {
    /// The command line this act is equal to.
    pub fn command(&self) -> String {
        String::new()
    }

    /// Carries the act out as `actor`, through the command's own function.
    pub fn run(&self, _store: &Store, _actor: Actor) -> Result<Output> {
        Err(anyhow::anyhow!("not built"))
    }
}

/// The line the view shows for a result: the first line of the command's output, or the
/// error and its cause on one line.
pub fn result_line(result: &Result<Output>) -> String {
    let _ = result;
    String::new()
}
