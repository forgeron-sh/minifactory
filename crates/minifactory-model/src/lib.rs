//! Minifactory's data model and rules.
//!
//! This crate does no I/O: the same rules must run in the CLI, in a supervision app and
//! in any future server.

pub mod drive;
pub mod entity;
pub mod id;
pub mod progress;
pub mod role;

pub use drive::{Drive, DriveFieldError, Layout, Lifetime, Readers, Scope};
pub use entity::{Decision, DecisionStatus, FixItem, Milestone, Mission, PlanIssue};
pub use id::{
    DecisionId, DriveId, EntityId, EntityKind, FixId, IdError, IdsExhausted, MilestoneId,
    MissionId, NumberedId, WorkItemId, next,
};
pub use progress::{
    ContentHash, Event, FixEvent, FixSnapshot, FixState, MAX_FIX_ROUNDS, MilestoneEvent,
    MilestoneSnapshot, MilestoneState, Progress, Refusal, Round, Snapshot, Step, Timestamp,
};
pub use role::{HumanForm, Role, RoleError};
