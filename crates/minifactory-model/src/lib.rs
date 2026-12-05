//! Minifactory's data model and rules.
//!
//! This crate does no I/O: the same rules must run in the CLI, in a supervision app and
//! in any future server.

pub mod agent;
pub mod alert;
pub mod architecture;
pub mod bench;
pub mod change;
pub mod debt;
pub mod decision;
pub mod defect;
pub mod delivery;
pub mod drive;
pub mod entity;
pub mod event;
pub mod flow;
pub mod friction;
pub mod gate;
pub mod glob;
pub mod id;
pub mod initiative;
pub mod knowledge;
pub mod mission_check;
pub mod note;
pub mod plain_note;
pub mod product;
pub mod progress;
pub mod question;
pub mod replay;
pub mod research;
pub mod review;
pub mod risk;
pub mod role;
pub mod rule;
pub mod schedule;
pub mod session;
pub mod settings;
pub mod stored;
pub mod strategic_initiative;
pub mod sweep;
pub mod ticket;
pub mod trap;
pub mod usage;
pub mod workflow;

pub use agent::{AgentDecl, AgentKind, Agents, AgentsError};
pub use change::{
    CHANGE_LABEL, ChangeId, ChangeIdError, ChangeReport, ChangeRuns, ChangeText, CheckJob,
    CheckRun, Checks, ChecksOutcome, FailedJob, Head, Mergeability, Rounds, RunState, change_text,
    failure_findings, mission_branch, round_causes,
};
pub use delivery::{Delivery, DeliveryEvent, DeliveryStatus, Origin};
pub use drive::content::{
    ContentIssue, DriveEntry, DriveLimits, EntryKind, IMPOSED_FOLDERS, ImageFormat, PathIssue,
    check_path,
};
pub use drive::{
    BoundState, CleanRefusal, Drive, DriveEvent, DriveFieldError, DriveIssue, Layout, Lifetime,
    Readers, Scope,
};
pub use entity::{
    Authorizes, Decision, DecisionEvent, DecisionStatus, Difficulty, DifficultyError, FixItem,
    Milestone, Mission, ModelName, ModelNameError, PlanIssue, Unsettled,
};
pub use flow::{
    Board, BoardError, Change, Declaration, Finding, FlowIssue, Group, Hold, MissionEvent,
    MissionSnapshot, MissionState, MissionStep, Resolution, StateError, Verdict, parse_state,
    state_names,
};
pub use gate::{Gate, GateError, Passage, Policy, PolicyError, decide};
pub use id::{
    AlertId, ArchitectureId, BenchId, DebtId, DecisionId, DefectId, DeliveryId, DriveId, EntityId,
    EntityKind, FixId, IdError, IdsExhausted, InitiativeId, MilestoneId, MissionId, NoteId,
    NumberedId, ProductId, QuestionId, ResearchId, RiskId, SessionId, StrategicInitiativeId,
    TicketId, TrapId, WorkItemId, next,
};
pub use initiative::{Initiative, InitiativeError, InitiativeEvent, InitiativeStatus};
pub use progress::{
    ContentHash, FixEvent, FixSnapshot, FixState, MAX_FIX_ROUNDS, MAX_MERGE_ROUNDS, MilestoneEvent,
    MilestoneSnapshot, MilestoneState, Refusal, Snapshot, SnapshotIssue, Step, Timestamp,
};
pub use question::{
    Answer, Answerer, Declined, Destination, MAX_OPTIONS, Question, QuestionError, QuestionEvent,
    QuestionState, Route,
};
pub use research::{
    Changed, Periods, Research, ResearchError, ResearchEvent, ResearchKind, Revision, StaleReason,
    Staleness, stale_among,
};
pub use role::{HumanForm, Role, RoleError};
pub use session::{
    Ending, Session, SessionCost, SessionEnd, SessionError, SessionEvent, SessionState,
};
pub use settings::{
    AgentRole, AgentSetting, Effort, Flow, MergeMethod, Setting, Settings, SettingsEvent,
    SettingsRefusal,
};
pub use strategic_initiative::{Reading, StrategicEvent, StrategicInitiative, StrategicStatus};
pub use ticket::{
    Dismissal, Properties, Source, Ticket, TicketError, TicketEvent, TicketStatus, TicketType,
};
