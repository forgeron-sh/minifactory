//! What the view can do to an item: one act, as a value (DEC-0028).

use crate::state::Store;
use anyhow::Result;
use minifactory_model::Resolution;

use crate::actor::Actor;
use crate::failure::Failure;
use crate::output::Output;

/// One act on one item, with the text it needs. It is the act of an existing command: the
/// view shows [`Act::command`] before it runs, and [`Act::run`] calls the function that
/// command calls.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Act {
    Answer {
        id: String,
        text: String,
    },
    Ready {
        id: String,
    },
    Accept {
        id: String,
    },
    Reject {
        id: String,
    },
    Release {
        id: String,
    },
    Resolve {
        id: String,
        resolution: Resolution,
    },
    Hold {
        id: String,
        reason: String,
    },
    Activate {
        id: String,
    },
    Finish {
        id: String,
    },
    AbandonInitiative {
        id: String,
    },
    Acknowledge {
        id: String,
    },
    AcceptRisk {
        id: String,
    },
    Close {
        id: String,
    },
    AbandonMission {
        id: String,
    },
    /// Enter on a row of the Settings page.
    ChangeSetting {
        setting: minifactory_model::Setting,
    },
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
            Self::ChangeSetting { setting } => {
                format!("settings: {}", super::factory::said(setting))
            }
        }
    }

    /// Carries the act out as `actor`, through the function its command calls, so the
    /// gate, the checks and the record are the command's, and the command's own line that
    /// says what was not sent, read on the store the act ran on.
    pub fn run(&self, store: &Store, actor: Actor) -> Result<Output> {
        self.carried(store, actor)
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
            Self::ChangeSetting { setting } => {
                store
                    .client()?
                    .change_settings(setting.clone(), crate::drive::role_of(actor))?;
                Ok(Output::new(
                    vec![super::factory::said(setting)],
                    serde_json::json!({ "setting": setting }),
                ))
            }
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

/// A kind of record an act key acts on (DEC-0082).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Record {
    Mission,
    Decision,
    Question,
    /// DEC-0048's initiative, until MIS-0126 makes it a delivery.
    Initiative,
    Alert,
    Risk,
}

impl Record {
    #[cfg(test)]
    pub const ALL: [Self; 6] = [
        Self::Mission,
        Self::Decision,
        Self::Question,
        Self::Initiative,
        Self::Alert,
        Self::Risk,
    ];
}

/// One row of the act table: a key that acts on a record of `record` in one of `states`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActKey {
    pub record: Record,
    pub states: &'static [&'static str],
    pub key: char,
    pub label: &'static str,
}

const fn row(
    record: Record,
    states: &'static [&'static str],
    key: char,
    label: &'static str,
) -> ActKey {
    ActKey {
        record,
        states,
        key,
        label,
    }
}

/// The act keys, by record and state: the one table the pages fill (DEC-0082). A key in
/// another state, or outside the table, does nothing. A mission's state is its own, but
/// `queued` for a done mission whose merge is still to do, which can be held.
pub const ACTS: [ActKey; 15] = [
    row(Record::Mission, &["draft"], 'v', "validate"),
    row(
        Record::Mission,
        &["ready", "running", "review", "queued"],
        'h',
        "hold",
    ),
    row(Record::Mission, &["held"], 'u', "release"),
    row(
        Record::Mission,
        &["draft", "ready", "running", "review", "held"],
        'x',
        "abandon",
    ),
    // A mission refused after its last round of fix (DEC-0028); the human settles it. `v`
    // as DEC-0082 gives the human gate, so `d` stays the deletion of a view.
    row(Record::Mission, &["problem"], 'v', "done"),
    row(Record::Mission, &["problem"], 'x', "abandoned"),
    row(Record::Decision, &["proposed"], 'v', "accept"),
    row(Record::Decision, &["proposed"], 'x', "reject"),
    row(Record::Question, &["open"], 'a', "answer"),
    row(Record::Initiative, &["draft"], 'v', "activate"),
    // `v` on an active initiative, as DEC-0082 has it; today it finishes the initiative.
    row(Record::Initiative, &["active"], 'v', "done"),
    row(Record::Initiative, &["draft", "active"], 'x', "abandon"),
    row(Record::Alert, &["raised"], 'v', "acknowledge"),
    // A raised alert cannot be closed: the model refuses it.
    row(Record::Alert, &["acknowledged"], 'x', "close"),
    row(Record::Risk, &["open"], 'v', "accept"),
];

/// The rows of the table for a record of `record` in `state`.
pub fn acts_on(record: Record, state: &str) -> impl Iterator<Item = &'static ActKey> {
    ACTS.iter()
        .filter(move |act| act.record == record && act.states.contains(&state))
}

/// Whether `key` is an act key of the table on any record.
pub fn is_act_key(key: char) -> bool {
    ACTS.iter().any(|act| act.key == key)
}
