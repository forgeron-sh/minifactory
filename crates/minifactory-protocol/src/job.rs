//! Jobs, claims and leases (DEC-0102): what a runner sends to take a job, to keep it and
//! to end it, and what the server answers. The decision of which job a claim gets is the
//! server's, from the model's rules.

use minifactory_model::schedule::{JobKind, Needs, Offer};
use minifactory_model::{MissionId, SessionId, TicketId};
use serde::{Deserialize, Serialize};

use crate::message::EndSession;

/// A runner asks for a job it can run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Claim {
    pub offer: Offer,
    /// Free text kept on the session the claim starts: where the runner is.
    pub host: String,
}

/// One job, as a claim hands it out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Job {
    pub id: u64,
    #[serde(default)]
    pub kind: JobKind,
    /// Present exactly when the kind is `flow`: a triage job belongs to the project.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mission: Option<MissionId>,
    /// The tickets a triage job treats, oldest first; none for a flow job.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub batch: Vec<TicketId>,
    /// The session the claim started, which the job's token is scoped to.
    pub session: SessionId,
    pub needs: Needs,
    /// Unix seconds: the lease ends then unless a heartbeat renews it.
    pub lease_expires: u64,
}

/// What a claim answers: the job and the token that writes for it, and nothing when no
/// job fits.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Claimed {
    pub job: Job,
    /// Shown once. It writes the entities of the job's mission and session, and nothing
    /// else, until the job ends or its lease expires.
    pub token: String,
}

/// What a session used so far, from its start: each heartbeat replaces the last.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Usage {
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub minutes: u64,
    /// In millionths of a US dollar, as the agent reports.
    pub cost_micros_usd: u64,
}

/// What a heartbeat answers: the lease, renewed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lease {
    pub job: u64,
    pub lease_expires: u64,
}

/// How a runner ended its job.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Done,
    Failed,
}

impl Outcome {
    pub const fn as_str(self) -> &'static str {
        match self {
            Outcome::Done => "done",
            Outcome::Failed => "failed",
        }
    }
}

/// One pool a runner offered, and the sessions leased on it now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PoolBusy {
    pub pool: minifactory_model::schedule::Pool,
    pub busy: u32,
    /// Unix seconds of the claim that last offered it.
    pub seen: u64,
}

/// The end of a job: how it went, and the end of its session, written together with its
/// log (DEC-0044).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Finish {
    pub outcome: Outcome,
    pub end: EndSession,
}

/// What a job token is scoped to: its job, the mission and the session of its claim. A
/// token with no mission is the triage job's: it is scoped to the project and the role
/// `triage`, and the tickets of its job's batch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobScope {
    pub job: u64,
    pub mission: Option<MissionId>,
    pub session: SessionId,
}

/// One entry of the human's inbox that the server itself writes, with the key that keeps
/// it to one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InboxEntry {
    pub key: String,
    pub text: String,
    pub created: u64,
}

/// `minifactory run`: the human asks the server to release the jobs it holds, for these
/// missions or for the project-bound triage session. Nothing is started by the request:
/// a runner takes the job when it is free.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Release {
    pub missions: Vec<MissionId>,
    pub triage: bool,
}

/// Where one open job waits after a release.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Waiting {
    pub job: u64,
    /// `None` for a job bound to the project.
    pub mission: Option<MissionId>,
    pub role: String,
    /// `queued`, `held` or `leased`.
    pub state: String,
    /// How many queued jobs a runner takes before this one; none for a job already leased.
    pub ahead: u64,
}

/// What a release answers: each job the request named, where it waits, and the missions
/// the flow calls for no session on.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Released {
    pub waiting: Vec<Waiting>,
    pub none: Vec<MissionId>,
}
