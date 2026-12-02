//! Minifactory's data model and rules.
//!
//! This crate does no I/O: the same rules must run in the CLI, in a supervision app and
//! in any future server.

pub mod drive;
pub mod entity;
pub mod flow;
pub mod glob;
pub mod id;
pub mod initiative;
pub mod progress;
pub mod question;
pub mod role;
pub mod session;

pub use drive::content::{
    ContentIssue, DriveEntry, DriveLimits, EntryKind, IMPOSED_FOLDERS, PathIssue, check_path,
};
pub use drive::{Drive, DriveEvent, DriveFieldError, DriveIssue, Layout, Lifetime, Readers, Scope};
pub use entity::{
    Decision, DecisionEvent, DecisionStatus, Difficulty, DifficultyError, FixItem, Lane, LaneError,
    Milestone, Mission, ModelName, ModelNameError, PlanIssue, Unsettled,
};
pub use flow::{
    Board, BoardError, Change, Declaration, Finding, FlowIssue, Group, Hold, MissionEvent,
    MissionSnapshot, MissionState, MissionStep, Resolution, StateError, Verdict, parse_state,
    state_names,
};
pub use id::{
    DecisionId, DriveId, EntityId, EntityKind, FixId, IdError, IdsExhausted, InitiativeId,
    MilestoneId, MissionId, NumberedId, QuestionId, SessionId, WorkItemId, next,
};
pub use initiative::{
    Initiative, InitiativeError, InitiativeEvent, InitiativeProgress, InitiativeState,
};
pub use progress::{
    ContentHash, FixEvent, FixSnapshot, FixState, MAX_FIX_ROUNDS, MAX_MERGE_ROUNDS, MilestoneEvent,
    MilestoneSnapshot, MilestoneState, Refusal, Snapshot, SnapshotIssue, Step, Timestamp,
};
pub use question::{Answer, MAX_OPTIONS, Question, QuestionError, QuestionEvent, QuestionState};
pub use role::{HumanForm, Role, RoleError};
pub use session::{Ending, Session, SessionEnd, SessionError, SessionEvent, SessionState};
