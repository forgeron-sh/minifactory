//! The Settings page under Factory as data (DEC-0074, DEC-0081): the rows of its four
//! blocks, Agents, Flow, Gates and Machines, and what Enter does on each. Pure functions of the
//! factory's [`Settings`], so they are tested without a terminal.

use minifactory_model::{AgentRole, Gate, ModelName, Policy, Setting, Settings};
use minifactory_protocol::PoolBusy;

/// The models Enter on a role goes through, in order. A role that runs the machine's own
/// choice, or a model outside the list, starts at the first.
pub const MODELS: [&str; 3] = ["opus", "sonnet", "haiku"];

/// The three titled blocks of the page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Block {
    Agents,
    Flow,
    Gates,
    Machines,
}

impl Block {
    pub const fn title(self) -> &'static str {
        match self {
            Self::Agents => "Agents",
            Self::Flow => "Flow",
            Self::Gates => "Gates",
            Self::Machines => "Machines",
        }
    }

    pub const fn hint(self) -> &'static str {
        match self {
            Self::Agents => "the model and effort of each role",
            Self::Flow => "the numbers of the flow",
            Self::Gates => "who acts at each gate",
            Self::Machines => "the pools runners offered, with their busy slots",
        }
    }
}

/// What Enter does on a row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Enter {
    /// Gives the setting this value.
    Set(Setting),
    /// A gate that stays `human` whatever is written (DEC-0010).
    Fixed(Gate),
    /// A number the page shows and does not cycle.
    Shown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub block: Block,
    pub label: String,
    pub value: String,
    pub enter: Enter,
}

/// The model after `current` in [`MODELS`].
fn next_model(current: Option<&ModelName>) -> Option<ModelName> {
    let at = current
        .and_then(|model| MODELS.iter().position(|name| *name == model.as_str()))
        .map_or(0, |at| (at + 1) % MODELS.len());
    MODELS
        .get(at)
        .and_then(|name| ModelName::try_from((*name).to_owned()).ok())
}

/// Every row of the page, block after block.
pub fn rows(settings: &Settings, pools: &[PoolBusy]) -> Vec<Row> {
    let mut rows = Vec::new();
    for role in AgentRole::ALL {
        let agent = settings.agent(role);
        let model = agent.model.as_ref();
        let value = match (model, agent.effort) {
            (Some(model), Some(effort)) => format!("{model}, {effort:?}").to_lowercase(),
            (Some(model), None) => model.to_string(),
            (None, Some(effort)) => format!("machine's model, {effort:?}").to_lowercase(),
            (None, None) => "machine's model".to_owned(),
        };
        let enter =
            next_model(model).map_or(Enter::Shown, |next| Enter::Set(Setting::Model(role, next)));
        rows.push(Row {
            block: Block::Agents,
            label: role.as_str().to_owned(),
            value,
            enter,
        });
    }
    let flow = &settings.flow;
    let shown = |label: &str, value: String| Row {
        block: Block::Flow,
        label: label.to_owned(),
        value,
        enter: Enter::Shown,
    };
    let or_none = |value: Option<String>| value.unwrap_or_else(|| "none".to_owned());
    rows.extend([
        shown("fix rounds", flow.fix_rounds.to_string()),
        shown(
            "merge method",
            format!("{:?}", flow.merge_method).to_lowercase(),
        ),
        shown("gating workflow", or_none(flow.gating_workflow.clone())),
        shown("pull request label", flow.pull_request_label.clone()),
        shown("sessions at once", flow.sessions_at_once.to_string()),
        shown("dispatch", flow.dispatch.as_str().to_owned()),
        shown(
            "inspection every",
            format!("{} missions", flow.inspection_every),
        ),
        shown(
            "monthly budget",
            or_none(
                flow.monthly_budget
                    .map(|cents| format!("{}.{:02}", cents / 100, cents % 100)),
            ),
        ),
        shown("budget warning", format!("{}%", flow.budget_warning)),
        shown("transcript days", flow.transcript_days.to_string()),
    ]);
    for gate in Gate::ALL {
        let policy = settings.policy(gate);
        let (value, enter) = if gate.is_fixed() {
            (format!("{policy} (fixed)"), Enter::Fixed(gate))
        } else {
            (
                policy.to_string(),
                Enter::Set(Setting::Gate(gate, policy.next())),
            )
        };
        rows.push(Row {
            block: Block::Gates,
            label: gate.to_string(),
            value,
            enter,
        });
    }
    for known in pools {
        let pool = &known.pool;
        let models: Vec<&str> = pool.models.iter().map(ModelName::as_str).collect();
        rows.push(Row {
            block: Block::Machines,
            label: pool.name.clone(),
            value: format!(
                "{} {}, {} busy, {}",
                pool.agent,
                pool.account.name,
                known.busy,
                models.join(", ")
            ),
            enter: Enter::Shown,
        });
    }
    rows
}

/// The policy a gate shows once Enter has given it the next one, for the line that says
/// what was done.
pub fn said(setting: &Setting) -> String {
    match setting {
        Setting::Model(role, model) => format!("{role} runs {model}"),
        Setting::Gate(gate, policy) => format!("gate {gate} is now {policy}"),
        Setting::ResearchPeriod(kind, days) => format!("research {kind} is trusted {days} days"),
        Setting::Effort(role, effort) => format!("{role} effort {effort:?}").to_lowercase(),
        Setting::Billing(role, _)
        | Setting::Fallback(role, _)
        | Setting::Isolation(role, _)
        | Setting::Tags(role, _) => format!("what {role} needs from a runner changed"),
        Setting::FixRounds(_)
        | Setting::MergeMethod(_)
        | Setting::GatingWorkflow(_)
        | Setting::PullRequestLabel(_)
        | Setting::SessionsAtOnce(_)
        | Setting::Dispatch(_)
        | Setting::Triage(_)
        | Setting::TriageSettle(_)
        | Setting::TriageBatch(_)
        | Setting::InspectionEvery(_)
        | Setting::MonthlyBudget(_)
        | Setting::BudgetWarning(_)
        | Setting::TranscriptDays(_)
        | Setting::QuestionDelayDays(_)
        | Setting::PoolMargin(_) => "a flow setting changed".to_owned(),
    }
}

/// The line Enter on a row that cannot change says.
pub fn unchanged(enter: &Enter) -> Option<String> {
    match enter {
        Enter::Set(_) => None,
        Enter::Fixed(gate) => Some(format!(
            "gate {gate} is fixed: it stays {} whatever is written",
            Policy::Human
        )),
        Enter::Shown => Some("this number is not cycled here".to_owned()),
    }
}
