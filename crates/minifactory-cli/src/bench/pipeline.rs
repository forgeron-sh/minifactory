//! The stages of a bench, run one at a time (DEC-0075). The agent does the thinking and the
//! measuring; what it returns is written here, through the model, so a stage that gets a
//! wrong answer writes nothing.

use std::path::Path;

use minifactory_model::bench::{
    Bench, BenchEvent, BenchState, Candidate, Confidence, Constraint, Criterion, Measure, Stage,
};
use minifactory_model::research::{Research, ResearchKind, Source};
use minifactory_model::{BenchId, EntityId, EntityKind, ResearchId, Role};
use minifactory_store::Record;
use serde::{Deserialize, Serialize};

use crate::failure::Failure;
use crate::shown;
use crate::state::Writer;
use crate::write::{Fault, now, retried};

/// What the frame stage returns.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Framing {
    #[serde(default)]
    pub constraints: Vec<Constraint>,
    pub criteria: Vec<Criterion>,
    #[serde(default)]
    pub script: Option<String>,
}

/// One finding the research stage wrote down, with the sources it rests on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Finding {
    pub title: String,
    pub finding: String,
    pub kind: ResearchKind,
    pub sources: Vec<Source>,
}

/// What the research and options stages return: the candidates, those that break a
/// constraint dropped with their reason, and what was learned.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Researched {
    pub candidates: Vec<Candidate>,
    #[serde(default)]
    pub findings: Vec<Finding>,
}

/// What a try returns for one option.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tried {
    pub measures: Vec<Measure>,
    #[serde(default)]
    pub summary: String,
}

/// What the recommend stage returns.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recommending {
    pub option: String,
    pub confidence: Confidence,
    pub evidence: String,
}

/// The agent that runs the stages. A real one is a Claude session under the skill of the
/// `bench` agent; a test gives a fake that answers from a script.
pub trait StageAgent {
    fn frame(&self, bench: &Bench) -> Result<Framing, Failure>;
    fn research(&self, bench: &Bench) -> Result<Researched, Failure>;
    /// Does the common task with `option` inside `worktree`, a throwaway checkout, and
    /// measures it with the script the frame named.
    fn try_option(&self, bench: &Bench, option: &str, worktree: &Path) -> Result<Tried, Failure>;
    fn recommend(&self, bench: &Bench) -> Result<Recommending, Failure>;
}

/// What one run of a stage did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ran {
    /// The stage ran and wrote its result.
    Done { stage: Stage, wrote: String },
    /// The bench waits on the human, who answers in the workshop or chooses.
    Waiting {
        state: BenchState,
        why: &'static str,
    },
    /// The bench is over.
    Over { state: BenchState },
}

const WHAT: &str = "cannot run a stage of the bench";

fn fix(id: BenchId) -> String {
    format!("minifactory show {id}")
}

fn read(writer: &Writer<'_>, id: BenchId) -> Result<(crate::state::Head, Bench), Fault> {
    match writer.store().read::<Bench>(id)? {
        Some(entry) => Ok((entry.head, entry.snapshot)),
        None => Err(shown::missing(&id, EntityKind::Bench).into()),
    }
}

fn append(
    writer: &Writer<'_>,
    id: BenchId,
    head: crate::state::Head,
    event: BenchEvent,
    actor: Role,
) -> Result<crate::state::Head, Fault> {
    Ok(writer.append::<Bench>(id, Some(head), &Record::Event(event), actor)?)
}

/// Runs the next stage of the bench, once. The stage is the one its state calls for; a bench
/// in the workshop with no round from the human, or already recommended, waits.
pub fn run_stage(
    writer: &Writer<'_>,
    id: BenchId,
    agent: &dyn StageAgent,
    actor: Role,
) -> Result<Ran, Failure> {
    retried(WHAT, &fix(id), || step(writer, id, agent, actor))
}

fn step(
    writer: &Writer<'_>,
    id: BenchId,
    agent: &dyn StageAgent,
    actor: Role,
) -> Result<Ran, Fault> {
    let (head, bench) = read(writer, id)?;
    match bench.state {
        BenchState::Asked => {
            let framing = agent.frame(&bench)?;
            let event = BenchEvent::Framed {
                bench: id,
                constraints: framing.constraints,
                criteria: framing.criteria,
                script: framing.script,
                at: now(),
            };
            append(writer, id, head, event, actor)?;
            Ok(Ran::Done {
                stage: Stage::Frame,
                wrote: "the constraints, the criteria and the script".to_owned(),
            })
        }
        BenchState::Researching if bench.options.is_empty() => {
            research(writer, &bench, head, agent, actor)
        }
        BenchState::Researching | BenchState::Trying => {
            try_next(writer, &bench, head, agent, actor)
        }
        BenchState::Workshop if bench.rounds.is_empty() => Ok(Ran::Waiting {
            state: bench.state,
            why: "the human has not answered in the workshop yet",
        }),
        BenchState::Workshop => {
            let rec = agent.recommend(&bench)?;
            let event = BenchEvent::Recommended {
                bench: id,
                option: rec.option.clone(),
                confidence: rec.confidence,
                evidence: rec.evidence,
                at: now(),
            };
            append(writer, id, head, event, actor)?;
            Ok(Ran::Done {
                stage: Stage::Recommend,
                wrote: format!("a recommendation: {}", rec.option),
            })
        }
        BenchState::Recommended => Ok(Ran::Waiting {
            state: bench.state,
            why: "the human chooses",
        }),
        BenchState::Decided | BenchState::Dropped => Ok(Ran::Over { state: bench.state }),
    }
}

/// Research and options: the findings become research entries that feed the bench, then
/// the candidates are written with them.
fn research(
    writer: &Writer<'_>,
    bench: &Bench,
    head: crate::state::Head,
    agent: &dyn StageAgent,
    actor: Role,
) -> Result<Ran, Fault> {
    let id = bench.id;
    let found = agent.research(bench)?;
    // Checked before any number is taken, so a refusal burns none.
    if !found
        .candidates
        .iter()
        .any(|candidate| candidate.dropped.is_none())
    {
        return Err(Failure::new(
            WHAT,
            "the agent left no candidate that survives",
            Some(fix(id)),
        )
        .into());
    }
    for finding in &found.findings {
        Research::check(&finding.title, &finding.finding, &finding.sources)
            .map_err(|err| Failure::new(WHAT, err, Some(fix(id))))?;
    }
    let mut written: Vec<ResearchId> = Vec::new();
    for finding in found.findings {
        let number = writer.allocate::<ResearchId>(actor)?;
        let entry = Research::new(
            number,
            finding.title,
            finding.finding,
            finding.kind,
            finding.sources,
            actor,
            now(),
            vec![EntityId::Bench(id)],
        )
        .map_err(|err| Failure::new(WHAT, err, Some(fix(id))))?;
        writer.append::<Research>(number, None, &Record::Created(entry), actor)?;
        written.push(number);
    }
    let count = written.len();
    let event = BenchEvent::Researched {
        bench: id,
        candidates: found.candidates,
        research: written,
        at: now(),
    };
    append(writer, id, head, event, actor)?;
    Ok(Ran::Done {
        stage: Stage::Research,
        wrote: format!("{count} research entries and the options"),
    })
}

/// Try: the first option not yet tried, in a throwaway worktree. When it was the last, the
/// bench goes to the workshop.
fn try_next(
    writer: &Writer<'_>,
    bench: &Bench,
    head: crate::state::Head,
    agent: &dyn StageAgent,
    actor: Role,
) -> Result<Ran, Fault> {
    let id = bench.id;
    let mut untried = bench.survivors().filter(|option| option.tried.is_none());
    let Some(option) = untried.next() else {
        append(
            writer,
            id,
            head,
            BenchEvent::Presented {
                bench: id,
                at: now(),
            },
            actor,
        )?;
        return Ok(Ran::Done {
            stage: Stage::Try,
            wrote: "the workshop is open".to_owned(),
        });
    };
    let name = option.name.clone();
    let last = untried.next().is_none();
    let position = bench
        .options
        .iter()
        .position(|candidate| candidate.name == name)
        .unwrap_or_default();
    let tried = super::trial::with_worktree(writer.store(), id, position, |dir| {
        agent.try_option(bench, &name, dir)
    })?;
    let event = BenchEvent::Tried {
        bench: id,
        option: name.clone(),
        measures: tried.measures,
        summary: tried.summary,
        at: now(),
    };
    let head = append(writer, id, head, event, actor)?;
    if last {
        append(
            writer,
            id,
            head,
            BenchEvent::Presented {
                bench: id,
                at: now(),
            },
            actor,
        )?;
    }
    Ok(Ran::Done {
        stage: Stage::Try,
        wrote: format!("the try of {name}"),
    })
}
