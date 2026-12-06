//! The server's tick (MIS-0251): every `sweep.every` seconds each project writes what has
//! come due. The server is the orchestrator (DEC-0110), so a project with no runner still
//! assumes its questions. What is due is the model's to say; this file only reads the
//! project, asks, and writes each answer as the policy (DEC-0074) through the project's
//! writer, one transaction per write.

use std::future::Future;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use minifactory_model::sweep::{Due, Open, assumed, due, gates_due, tickets_due};
use minifactory_model::{
    Change, DeliveryEvent, DeliveryStatus, EntityId, Gate, Group, MissionEvent, MissionId,
    MissionSnapshot, MissionState, Question, ReviewRoute, Role, Timestamp,
};
use minifactory_protocol::{
    Append, Command, Entity, Event, GroupWrite, Kind, Refusal, TokenKind, Version,
};
use tokio::task::JoinHandle;

use crate::project::Project;
use crate::writer::{Caller, FLOW_TOKEN, Work};

/// The shortest time between two sweeps a configuration may ask for.
pub const MIN_EVERY: Duration = Duration::from_secs(5);

/// The time between two sweeps when `server.toml` says nothing.
pub const DEFAULT_EVERY: Duration = Duration::from_secs(60);

/// The wall clock, as the model counts time.
pub fn system_now() -> Timestamp {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    Timestamp::from_unix_seconds(seconds)
}

/// The gate a mission waits at in `human`: the one its valid review was routed through,
/// and the human gate before the merge for a mission routed before routes existed.
fn human_gate_of(snapshot: &MissionSnapshot) -> Option<Gate> {
    match snapshot.route {
        Some(ReviewRoute::Human(gate)) => Some(gate),
        // A mission in `human` before routes existed asked for a human itself.
        None => Some(Gate::HumanBeforeMerge),
        // Routed to the merge, it has no business in `human`: left alone.
        Some(ReviewRoute::Merge) => None,
    }
}

/// The time the record began to wait: the last thing written to it.
async fn waiting_since(project: &Project, id: EntityId) -> Result<Timestamp, Refusal> {
    let history = project.history(id).await?;
    Ok(Timestamp::from_unix_seconds(
        history.last().map_or(0, |logged| logged.time),
    ))
}

/// What waits at a gate whose policy may let it through (DEC-0074).
async fn open_gates(project: &Project) -> Result<Vec<(Open, u64)>, Refusal> {
    let mut open = Vec::new();
    for item in project.entities(Kind::Mission).await? {
        let Entity::Mission(snapshot) = item.entity else {
            continue;
        };
        let gate = match snapshot.state {
            MissionState::Draft => Gate::ValidateMission,
            MissionState::Human => match human_gate_of(&snapshot) {
                Some(gate) => gate,
                None => continue,
            },
            MissionState::Ready
            | MissionState::Running
            | MissionState::Checks
            | MissionState::Review
            | MissionState::Done
            | MissionState::Problem
            | MissionState::Abandoned
            | MissionState::Held => continue,
        };
        let target = EntityId::Mission(snapshot.mission.id);
        let opened = waiting_since(project, target).await?;
        open.push((
            Open {
                gate,
                target,
                opened,
            },
            item.sequence,
        ));
    }
    for item in project.entities(Kind::Delivery).await? {
        let Entity::Delivery(delivery) = item.entity else {
            continue;
        };
        if delivery.status != DeliveryStatus::Planned {
            continue;
        }
        let target = EntityId::Delivery(delivery.id);
        let opened = waiting_since(project, target).await?;
        open.push((
            Open {
                gate: Gate::StartDelivery,
                target,
                opened,
            },
            item.sequence,
        ));
    }
    Ok(open)
}

/// The write that passes `target`'s gate, as the policy.
fn passage(gate: Gate, target: EntityId, sequence: u64, actor: Role) -> Option<Work> {
    match (gate, target) {
        (Gate::ValidateMission, EntityId::Mission(mission)) => Some(flow_group(
            mission,
            sequence,
            actor,
            MissionEvent::Validated { mission },
        )),
        (Gate::HumanBeforeMerge | Gate::MergeOnValidReview, EntityId::Mission(mission)) => {
            Some(flow_group(
                mission,
                sequence,
                actor,
                MissionEvent::HumanApproved { mission },
            ))
        }
        (Gate::StartDelivery, EntityId::Delivery(delivery)) => {
            Some(Work::Command(Command::Append(Append {
                actor,
                id: target,
                sequence,
                event: Event::Delivery(DeliveryEvent::Activated { delivery }),
            })))
        }
        // The other gates pass a record that has no waiting state yet, or are fixed.
        (
            Gate::AcceptDecision
            | Gate::AcceptRisk
            | Gate::TriageTicket
            | Gate::FreezeRelease
            | Gate::CutRelease
            | Gate::StartTrial
            | Gate::ValidateMission
            | Gate::HumanBeforeMerge
            | Gate::MergeOnValidReview
            | Gate::StartDelivery,
            _,
        ) => None,
    }
}

fn flow_group(mission: MissionId, sequence: u64, actor: Role, event: MissionEvent) -> Work {
    let id = EntityId::Mission(mission);
    Work::Command(Command::Group(GroupWrite {
        actor,
        mission,
        changes: Group::new(vec![Change::Mission(event)]),
        read: vec![Version { id, sequence }],
    }))
}

/// Writes what has come due on `project` at `now`, and says how many writes it made. A
/// write that fails does not hide the others: the first failure is returned once they have
/// all been tried, and the next sweep tries again.
pub async fn sweep(project: &Project, now: Timestamp) -> Result<usize, Refusal> {
    let settings = project.settings().await?.settings;
    let versioned = project.entities(Kind::Question).await?;
    let mut questions = Vec::new();
    let mut sequences = std::collections::HashMap::new();
    for item in versioned {
        if let Entity::Question(question) = item.entity {
            sequences.insert(question.id, item.sequence);
            questions.push(question);
        }
    }
    let waiting = open_gates(project).await?;
    let open: Vec<Open> = waiting.iter().map(|(open, _)| *open).collect();
    let mut writes: Vec<Work> = Vec::new();
    for write in due(&questions as &[Question], &settings, now) {
        if let Due::AssumeQuestion { question, at } = write {
            let Some(sequence) = sequences.get(&question).copied() else {
                continue;
            };
            writes.push(Work::Command(Command::Append(Append {
                actor: write.actor(),
                id: EntityId::Question(question),
                sequence,
                event: Event::Question(assumed(at)),
            })));
        }
    }
    for write in gates_due(&open, &settings, now) {
        if let Due::PassGate { gate, target, .. } = write {
            let Some(sequence) = waiting
                .iter()
                .find(|(open, _)| open.target == target)
                .map(|(_, sequence)| *sequence)
            else {
                continue;
            };
            if let Some(work) = passage(gate, target, sequence, write.actor()) {
                writes.push(work);
            }
        }
    }
    let mut tickets = Vec::new();
    let mut ticket_sequences = std::collections::HashMap::new();
    for item in project.entities(Kind::Ticket).await? {
        if let Entity::Ticket(ticket) = item.entity {
            ticket_sequences.insert(ticket.id, item.sequence);
            tickets.push(ticket);
        }
    }
    for write in tickets_due(&tickets, &settings, now) {
        let (Due::AcceptTicket { ticket, .. }, Some(event)) = (&write, write.ticket_event()) else {
            continue;
        };
        let Some(sequence) = ticket_sequences.get(ticket).copied() else {
            continue;
        };
        writes.push(Work::Command(Command::Append(Append {
            actor: write.actor(),
            id: EntityId::Ticket(*ticket),
            sequence,
            event: Event::Ticket(event),
        })));
    }
    let mut written = 0;
    let mut first_failure = None;
    for work in writes {
        match project
            .write(Caller::new(FLOW_TOKEN, TokenKind::Runner), work)
            .await
        {
            Ok(_) => written += 1,
            // Moved since it was read, e.g. answered: the next sweep reads it again.
            Err(Refusal::Moved { .. }) => {}
            Err(err) => {
                first_failure.get_or_insert(err);
            }
        }
    }
    // The leases that lapsed put their jobs back and mark their sessions lost (DEC-0102).
    // Not counted: they are no question assumed, and a claim does the same on its own.
    if let Err(err) = project
        .write(
            Caller::new(FLOW_TOKEN, TokenKind::Runner),
            Work::Expire {
                at: now.as_unix_seconds(),
            },
        )
        .await
    {
        first_failure.get_or_insert(err);
    }
    match first_failure {
        Some(err) => Err(err),
        None => Ok(written),
    }
}

/// Runs `once` every `every`, the first time at once, so a server that restarts catches up
/// before anything else. A failure is said once through `say` and the next tick tries
/// again, as the checks poll does; the same failure on the next tick is not said again.
pub async fn run<F, Fut>(every: Duration, mut once: F, say: impl Fn(&str))
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<usize, Refusal>>,
{
    let mut ticks = tokio::time::interval(every);
    let mut saying: Option<String> = None;
    loop {
        ticks.tick().await;
        match once().await {
            Ok(_) => saying = None,
            Err(err) => {
                let said = err.to_string();
                if saying.as_ref() != Some(&said) {
                    say(&said);
                }
                saying = Some(said);
            }
        }
    }
}

/// Sweeps `project` every `every` for as long as the server runs.
pub fn tick(project: Arc<Project>, every: Duration) -> JoinHandle<()> {
    tokio::spawn(async move {
        run(
            every,
            || {
                let project = Arc::clone(&project);
                async move { sweep(&project, system_now()).await }
            },
            |said| eprintln!("sweep: {said}"),
        )
        .await;
    })
}
