//! Minifactory's own event types. Each has a JSON Schema in `schemas/` and a version
//! suffix: a breaking change is a new type, never an edited one (DEC-0090).

use crate::EntityKind;

/// One type of the registry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegisteredType {
    pub name: &'static str,
    /// The JSON Schema of the type's `data`.
    pub schema: &'static str,
    /// The keys of `data`, at any depth, whose values are content (DEC-0090): kept for
    /// the content horizon only, while every other value is kept for good.
    pub content: &'static [&'static str],
}

/// The free text of the store's records: bodies, reasons, answers and the like.
const RECORD_CONTENT: &[&str] = &[
    "body", "text", "reason", "next", "goal", "input", "options", "cause", "answer",
];

macro_rules! recorded {
    ($kind:literal) => {
        RegisteredType {
            name: concat!("dev.minifactory.", $kind, ".recorded.v1"),
            schema: include_str!(concat!(
                "../../schemas/dev.minifactory.",
                $kind,
                ".recorded.v1.json"
            )),
            content: RECORD_CONTENT,
        }
    };
}

pub const ALERT_FIRED: &str = "dev.minifactory.events.alert.fired.v1";
pub const ALERT_RESOLVED: &str = "dev.minifactory.events.alert.resolved.v1";

/// A span of a session's usage: one model, one billing, one speed (DEC-0112).
pub const USAGE_RECORDED: &str = "dev.minifactory.usage.recorded.v1";

/// The types of the `transcript` and `git` sources (DEC-0090).
pub const TRANSCRIPT_MESSAGE: &str = "dev.minifactory.transcript.message.v1";
pub const GIT_COMMIT: &str = "dev.minifactory.git.commit.v1";
pub const GIT_MERGE: &str = "dev.minifactory.git.merge.v1";
pub const GIT_REVERT: &str = "dev.minifactory.git.revert.v1";

/// The types of the `claude-code` source, one per Claude Code event that is kept.
pub const CLAUDE_CODE_TOOL_RESULT: &str = "dev.minifactory.claude_code.tool_result.v1";
pub const CLAUDE_CODE_TOOL_DECISION: &str = "dev.minifactory.claude_code.tool_decision.v1";
pub const CLAUDE_CODE_API_REQUEST: &str = "dev.minifactory.claude_code.api_request.v1";
pub const CLAUDE_CODE_API_ERROR: &str = "dev.minifactory.claude_code.api_error.v1";
pub const CLAUDE_CODE_API_REFUSAL: &str = "dev.minifactory.claude_code.api_refusal.v1";
pub const CLAUDE_CODE_COMPACTION: &str = "dev.minifactory.claude_code.compaction.v1";
pub const CLAUDE_CODE_PERMISSION_MODE_CHANGED: &str =
    "dev.minifactory.claude_code.permission_mode_changed.v1";

/// The types of the `checks` source: a run of the host's checks and each of its jobs.
pub const CHECKS_RUN: &str = "dev.minifactory.checks.run.v1";
pub const CHECKS_JOB: &str = "dev.minifactory.checks.job.v1";

pub const REGISTRY: &[RegisteredType] = &[
    recorded!("mission"),
    recorded!("milestone"),
    recorded!("fix"),
    recorded!("decision"),
    recorded!("drive"),
    recorded!("session"),
    recorded!("question"),
    recorded!("debt"),
    recorded!("defect"),
    recorded!("risk"),
    recorded!("note"),
    recorded!("trap"),
    recorded!("alert"),
    recorded!("delivery"),
    recorded!("initiative"),
    recorded!("ticket"),
    recorded!("product"),
    recorded!("research"),
    recorded!("bench"),
    recorded!("architecture"),
    recorded!("pitch"),
    RegisteredType {
        name: TRANSCRIPT_MESSAGE,
        schema: include_str!("../../schemas/dev.minifactory.transcript.message.v1.json"),
        content: &["text"],
    },
    RegisteredType {
        name: GIT_COMMIT,
        schema: include_str!("../../schemas/dev.minifactory.git.commit.v1.json"),
        content: &["summary"],
    },
    RegisteredType {
        name: GIT_MERGE,
        schema: include_str!("../../schemas/dev.minifactory.git.merge.v1.json"),
        content: &["summary"],
    },
    RegisteredType {
        name: GIT_REVERT,
        schema: include_str!("../../schemas/dev.minifactory.git.revert.v1.json"),
        content: &["summary"],
    },
    RegisteredType {
        name: CLAUDE_CODE_TOOL_RESULT,
        schema: include_str!("../../schemas/dev.minifactory.claude_code.tool_result.v1.json"),
        content: &[],
    },
    RegisteredType {
        name: CLAUDE_CODE_TOOL_DECISION,
        schema: include_str!("../../schemas/dev.minifactory.claude_code.tool_decision.v1.json"),
        content: &[],
    },
    RegisteredType {
        name: CLAUDE_CODE_API_REQUEST,
        schema: include_str!("../../schemas/dev.minifactory.claude_code.api_request.v1.json"),
        content: &[],
    },
    RegisteredType {
        name: CLAUDE_CODE_API_ERROR,
        schema: include_str!("../../schemas/dev.minifactory.claude_code.api_error.v1.json"),
        content: &["error"],
    },
    RegisteredType {
        name: CLAUDE_CODE_API_REFUSAL,
        schema: include_str!("../../schemas/dev.minifactory.claude_code.api_refusal.v1.json"),
        content: &[],
    },
    RegisteredType {
        name: CLAUDE_CODE_COMPACTION,
        schema: include_str!("../../schemas/dev.minifactory.claude_code.compaction.v1.json"),
        content: &["error"],
    },
    RegisteredType {
        name: CLAUDE_CODE_PERMISSION_MODE_CHANGED,
        schema: include_str!(
            "../../schemas/dev.minifactory.claude_code.permission_mode_changed.v1.json"
        ),
        content: &[],
    },
    RegisteredType {
        name: crate::friction::REPORT_EVENT,
        schema: include_str!("../../schemas/dev.minifactory.report.v1.json"),
        // What an agent wrote in its own words, kept for the content horizon only.
        content: &[
            "observed",
            "workaround",
            "cost",
            "evidence",
            "suspected-cause",
        ],
    },
    RegisteredType {
        name: USAGE_RECORDED,
        schema: include_str!("../../schemas/dev.minifactory.usage.recorded.v1.json"),
        content: &[],
    },
    RegisteredType {
        name: CHECKS_RUN,
        schema: include_str!("../../schemas/dev.minifactory.checks.run.v1.json"),
        content: &[],
    },
    RegisteredType {
        name: CHECKS_JOB,
        schema: include_str!("../../schemas/dev.minifactory.checks.job.v1.json"),
        content: &[],
    },
    RegisteredType {
        name: ALERT_FIRED,
        schema: include_str!("../../schemas/dev.minifactory.events.alert.fired.v1.json"),
        content: &[],
    },
    RegisteredType {
        name: ALERT_RESOLVED,
        schema: include_str!("../../schemas/dev.minifactory.events.alert.resolved.v1.json"),
        content: &[],
    },
];

/// The registered type named `name`.
pub fn registered(name: &str) -> Option<&'static RegisteredType> {
    REGISTRY.iter().find(|known| known.name == name)
}

/// The type of a commit of an entity of `kind`, as the `cli` source writes it.
pub const fn recorded_type(kind: EntityKind) -> &'static str {
    match kind {
        EntityKind::Mission => "dev.minifactory.mission.recorded.v1",
        EntityKind::Milestone => "dev.minifactory.milestone.recorded.v1",
        EntityKind::Fix => "dev.minifactory.fix.recorded.v1",
        EntityKind::Decision => "dev.minifactory.decision.recorded.v1",
        EntityKind::Drive => "dev.minifactory.drive.recorded.v1",
        EntityKind::Session => "dev.minifactory.session.recorded.v1",
        EntityKind::Question => "dev.minifactory.question.recorded.v1",
        EntityKind::Trap => "dev.minifactory.trap.recorded.v1",
        EntityKind::Delivery => "dev.minifactory.delivery.recorded.v1",
        EntityKind::Initiative => "dev.minifactory.initiative.recorded.v1",
        EntityKind::Ticket => "dev.minifactory.ticket.recorded.v1",
        EntityKind::Product => "dev.minifactory.product.recorded.v1",
        EntityKind::Research => "dev.minifactory.research.recorded.v1",
        EntityKind::Bench => "dev.minifactory.bench.recorded.v1",
        EntityKind::Architecture => "dev.minifactory.architecture.recorded.v1",
        EntityKind::Pitch => "dev.minifactory.pitch.recorded.v1",
    }
}

/// The version of a type name: the `N` of its `.vN` suffix.
pub fn version_of(name: &str) -> Option<u32> {
    let (_, suffix) = name.rsplit_once(".v")?;
    if suffix.is_empty() || !suffix.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    suffix.parse().ok()
}
