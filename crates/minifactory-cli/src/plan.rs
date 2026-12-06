//! The plan `mission new` reads: a mission and its milestones, checked whole by the
//! model before any identifier is allocated, so a refused plan writes nothing.

use std::num::NonZeroU32;
use std::path::Path;

use minifactory_model::rule::{Proposal, RuleName};
use minifactory_model::{
    DecisionId, DeliveryId, Difficulty, EntityId, Milestone, MilestoneId, Mission, MissionId,
    ModelName, PlanIssue, TicketId,
};
use serde::Deserialize;

use crate::failure::Failure;

/// The fix for a plan that cannot be used.
const PLAN_FORMAT: &str = "write title, body, decided = [\"DEC-…\"], difficulty = \"low\", \"medium\" or \"high\", model = \"<model name>\", optionally touches = [\"<path glob>\"], context = [\"<repository path>\"], delivery = \"DLV-…\" and closes = [\"<ticket ID>\"], and one [[milestones]] table per milestone with position, title and body, in the order of their positions";

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct PlanFile {
    title: String,
    #[serde(default)]
    body: String,
    #[serde(default)]
    decided: Vec<DecisionId>,
    #[serde(default)]
    touches: Vec<String>,
    #[serde(default)]
    context: Vec<String>,
    #[serde(default)]
    delivery: Option<DeliveryId>,
    #[serde(default)]
    closes: Vec<TicketId>,
    #[serde(default)]
    human_gate: bool,
    difficulty: String,
    model: String,
    milestones: Vec<PlannedFile>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct PlannedFile {
    position: NonZeroU32,
    title: String,
    #[serde(default)]
    body: String,
}

/// One milestone of a plan, before it has an identifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Planned {
    pub position: NonZeroU32,
    pub title: String,
    pub body: String,
}

impl Planned {
    /// The milestone this entry becomes under `id`, in `mission`.
    pub fn milestone(&self, id: MilestoneId, mission: MissionId) -> Milestone {
        Milestone::new(id, mission, self.position, self.title.clone()).with_body(self.body.clone())
    }

    /// Whether `milestone` is what this entry became, whatever its identifiers.
    pub fn is(&self, milestone: &Milestone) -> bool {
        milestone.position == self.position
            && milestone.title == self.title
            && milestone.body == self.body
    }
}

/// A plan whose milestones the model found sound, in the order of their positions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub title: String,
    pub body: String,
    pub decided: Vec<DecisionId>,
    /// The path globs the mission may change (DEC-0015).
    pub touches: Vec<String>,
    /// The repository paths the mission lists under context (DEC-0115).
    pub context: Vec<String>,
    /// The delivery the mission belongs to (DEC-0048), if it names one.
    pub delivery: Option<DeliveryId>,
    /// The tickets the mission closes (DEC-0065): each follows the mission.
    pub closes: Vec<TicketId>,
    /// A human approves the change before it merges.
    pub human_gate: bool,
    pub difficulty: Difficulty,
    pub model: ModelName,
    pub milestones: Vec<Planned>,
    /// The rule that proposed the mission and the notes it is for (DEC-0050). A plan file
    /// cannot set them: only [`Plan::of_proposal`] does.
    pub rule: Option<RuleName>,
    pub links: Vec<EntityId>,
}

impl Plan {
    /// The plan a rule's proposal becomes: one mission and its one milestone, as the
    /// model builds them, so `mission::create` writes it as it writes any plan.
    pub fn of_proposal(proposal: &Proposal) -> Result<Self, Failure> {
        let what = format!("cannot plan the mission rule {} proposed", proposal.rule);
        let refused = |err: minifactory_model::rule::ProposalError| Failure::new(&what, err, None);
        // The identifiers are replaced when the plan is written.
        let mission = proposal
            .mission(MissionId::new(1), vec![MilestoneId::new(1)])
            .map_err(refused)?;
        let milestone = proposal
            .milestone(MilestoneId::new(1), MissionId::new(1))
            .map_err(refused)?;
        // A mission the model builds from a `propose` action holds both.
        let (Some(difficulty), Some(model)) = (mission.difficulty, mission.model.clone()) else {
            return Err(Failure::new(
                &what,
                format!(
                    "its {} action gives no difficulty and model",
                    proposal.action.as_str()
                ),
                None,
            ));
        };
        Ok(Self {
            title: mission.title,
            body: mission.body,
            decided: mission.decided,
            touches: mission.touches,
            context: mission.context,
            delivery: mission.delivery,
            closes: mission.closes,
            human_gate: mission.human_gate,
            difficulty,
            model,
            milestones: vec![Planned {
                position: milestone.position,
                title: milestone.title,
                body: milestone.body,
            }],
            rule: mission.rule,
            links: mission.links,
        })
    }

    /// The mission this plan becomes under `id`, listing `milestones`.
    pub fn mission(&self, id: MissionId, milestones: Vec<MilestoneId>) -> Mission {
        let mut mission = Mission::new(id, self.title.clone()).with_body(self.body.clone());
        mission.decided.clone_from(&self.decided);
        mission.touches.clone_from(&self.touches);
        mission.context.clone_from(&self.context);
        mission.delivery = self.delivery;
        mission.closes.clone_from(&self.closes);
        mission.human_gate = self.human_gate;
        mission.difficulty = Some(self.difficulty);
        mission.model = Some(self.model.clone());
        mission.rule.clone_from(&self.rule);
        mission.links.clone_from(&self.links);
        mission.milestones = milestones;
        mission
    }
}

/// The identifier a check gives the plan's entry at `index`: its place in the file, so
/// the model's issues can be told back in the plan's own terms.
fn provisional(index: usize) -> MilestoneId {
    MilestoneId::new(u32::try_from(index).map_or(u32::MAX, |n| n.saturating_add(1)))
}

/// An issue of the model, told in terms of the plan's entries rather than the
/// provisional identifiers the check gave them.
fn told(issue: &PlanIssue) -> String {
    let entry = |id: MilestoneId| format!("entry {}", id.number());
    match issue {
        PlanIssue::DuplicatePosition {
            position,
            first,
            second,
        } => format!(
            "{} and {} both claim position {position}",
            entry(*first),
            entry(*second)
        ),
        PlanIssue::Gap { missing } => format!("no milestone at position {missing}"),
        PlanIssue::ListOrder {
            position,
            listed,
            expected,
        } => format!(
            "{} comes where position {position} is expected, which {} claims: the milestones are not in the order of their positions",
            entry(*listed),
            entry(*expected)
        ),
        // A check that gives each entry its own identifier never meets these; they are
        // told as the model words them all the same.
        PlanIssue::OtherMission { .. }
        | PlanIssue::DuplicateMilestone { .. }
        | PlanIssue::ListedTwice { .. }
        | PlanIssue::Missing { .. }
        | PlanIssue::NotListed { .. }
        | PlanIssue::ContextPath { .. } => issue.to_string(),
    }
}

/// Reads and checks the plan at `path`. Nothing is written: every refusal comes before
/// an identifier is allocated.
pub fn read(path: &Path) -> Result<Plan, Failure> {
    let what = format!("cannot read the plan {}", path.display());
    let text = std::fs::read_to_string(path).map_err(|err| {
        Failure::new(
            &what,
            err,
            Some("give the path of a plan file to --from".to_owned()),
        )
    })?;
    let file: PlanFile = toml::from_str(&text)
        .map_err(|err| Failure::new(&what, err.message(), Some(PLAN_FORMAT.to_owned())))?;
    let refused = |why: String| Failure::new(&what, why, Some(PLAN_FORMAT.to_owned()));
    if file.title.trim().is_empty() {
        return Err(refused("the mission's title is empty".to_owned()));
    }
    let difficulty: Difficulty = file
        .difficulty
        .parse()
        .map_err(|err| refused(format!("difficulty: {err}")))?;
    let model: ModelName = file
        .model
        .parse()
        .map_err(|err| refused(format!("model: {err}")))?;
    if file.milestones.is_empty() {
        return Err(refused(
            "it has no milestone, and a mission without one can never be reviewed".to_owned(),
        ));
    }
    if let Some(index) = file
        .milestones
        .iter()
        .position(|planned| planned.title.trim().is_empty())
    {
        return Err(refused(format!(
            "the title of entry {} is empty",
            index.saturating_add(1)
        )));
    }

    let milestones: Vec<Planned> = file
        .milestones
        .into_iter()
        .map(|planned| Planned {
            position: planned.position,
            title: planned.title,
            body: planned.body,
        })
        .collect();
    let plan = Plan {
        title: file.title,
        body: file.body,
        decided: file.decided,
        touches: file.touches,
        context: file.context,
        delivery: file.delivery,
        closes: file.closes,
        human_gate: file.human_gate,
        difficulty,
        model,
        milestones,
        rule: None,
        links: Vec::new(),
    };
    // The model checks the plan on provisional identifiers, one per entry, the mission
    // listing them in the file's order.
    let mission_id = MissionId::new(1);
    let ids: Vec<MilestoneId> = (0..plan.milestones.len()).map(provisional).collect();
    let definitions: Vec<Milestone> = plan
        .milestones
        .iter()
        .zip(&ids)
        .map(|(planned, id)| planned.milestone(*id, mission_id))
        .collect();
    let issues = plan.mission(mission_id, ids).plan_issues(&definitions);
    if !issues.is_empty() {
        let told: Vec<String> = issues.iter().map(told).collect();
        return Err(refused(format!(
            "the milestones have {} issue{}: {}",
            told.len(),
            if told.len() == 1 { "" } else { "s" },
            told.join("; ")
        )));
    }
    Ok(plan)
}
