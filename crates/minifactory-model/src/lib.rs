//! Minifactory's data model and rules.
//!
//! This crate does no I/O: the same rules must run in the CLI, in a supervision app and
//! in any future server.

pub mod agent;
pub mod architecture;
pub mod bench;
pub mod catalog;
pub mod change;
pub mod decision;
pub mod delivery;
pub mod drive;
pub mod entity;
pub mod event;
pub mod finish;
pub mod flow;
pub mod friction;
pub mod gate;
pub mod glob;
pub mod id;
pub mod initiative;
pub mod knowledge;
pub mod mission_check;
pub mod note;
pub mod pitch;
pub mod product;
pub mod progress;
pub mod question;
pub mod replay;
pub mod research;
pub mod review;
pub mod role;
pub mod rule;
pub mod schedule;
pub mod session;
pub mod settings;
pub mod stored;
pub mod sweep;
pub mod ticket;
pub mod trap;
pub mod usage;
pub mod workflow;
pub mod workspace;

pub use agent::{AgentDecl, AgentKind, Agents, AgentsError};
pub use catalog::{
    Ability, By, Catalog, CatalogError, Class, Model, Resolution as ModelResolution,
};
pub use change::{
    CHANGE_LABEL, ChangeId, ChangeIdError, ChangeReport, ChangeRuns, ChangeText, CheckJob,
    CheckRun, Checks, ChecksOutcome, FailedJob, Head, Mergeability, Rounds, RunState, change_text,
    failure_findings,
    logs::{LogWindow, WINDOW_MAX, first_failing_line, is_failing, strip_escapes},
    mission_branch, round_causes,
    runs::{Led, RunRecord, runs_of},
};
pub use delivery::{Delivery, DeliveryEvent, DeliveryStatus, Origin};
pub use drive::content::{
    ContentIssue, DriveEntry, DriveLimits, EntryKind, IMPOSED_FOLDERS, ImageFormat, PathIssue,
    check_path,
};
pub use drive::merge::{
    Base, CONFLICT_MARK, FileResolution, Held, Incoming, conflict_path, merge_lines, resolve,
};
pub use drive::{
    BoundState, CleanRefusal, Drive, DriveEvent, DriveFieldError, DriveIssue, Layout, Lifetime,
    Readers, Scope,
};
pub use entity::{
    Authorizes, Decision, DecisionEvent, DecisionStatus, Difficulty, DifficultyError, FixItem,
    Milestone, Mission, ModelName, ModelNameError, PlanIssue, Unsettled,
};
pub use finish::{Branch, FinishFacts, FinishReason, Report, check as check_finish};
pub use flow::{
    Board, BoardError, Change, Declaration, Finding, FlowIssue, Group, Hold, MissionEvent,
    MissionSnapshot, MissionState, MissionStep, Resolution, StateError, Verdict, parse_state,
    state_names,
};
pub use gate::{Gate, GateError, Passage, Policy, PolicyError, ReviewRoute, decide, review_route};
pub use id::{
    ArchitectureId, BenchId, DecisionId, DeliveryId, DriveId, EntityId, EntityKind, FixId, IdError,
    IdsExhausted, InitiativeId, MilestoneId, MissionId, NumberedId, PitchId, ProductId, QuestionId,
    ResearchId, SessionId, TicketId, TrapId, WorkItemId, next,
};
pub use initiative::{Initiative, InitiativeEvent, InitiativeStatus, Reading};
pub use pitch::{Pitch, PitchEvent, PitchStatus, Shape};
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
    AgentRole, AgentSetting, Dispatch, Effort, Flow, MergeMethod, Setting, Settings, SettingsEvent,
    SettingsRefusal,
};
pub use ticket::{
    Advice, Dismissal, Properties, Recommendation, Source, Ticket, TicketError, TicketEvent,
    TicketStatus, TicketType, may_pass_triage,
};
