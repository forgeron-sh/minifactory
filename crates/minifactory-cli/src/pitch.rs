//! `minifactory pitch`: the step before a mission, where a problem is understood and a
//! solution tried on paper (DEC-0072). Writing and moving a pitch is open to every role,
//! the `product` agent included. `bet` only proposes: accepting the decision it writes is
//! the bet, which the server makes in one write (a delivery created or extended, the pitch
//! and the requests it answers).

use anyhow::Result;
use minifactory_model::decision::{DecisionKind, Size, Template};
use minifactory_model::{
    Authorizes, Decision, DecisionId, DeliveryId, EntityId, EntityKind, InitiativeId, Pitch,
    PitchEvent, PitchId, PitchStatus, ResearchId, Shape, TicketId,
};
use minifactory_store::Record;
use serde_json::json;

use crate::actor::Actor;
use crate::drive::role_of;
use crate::failure::Failure;
use crate::output::Output;
use crate::shown;
use crate::write::{retried, writer};

const FIX: &str = "minifactory pitch --help";

fn written(pitch: &Pitch) -> Output {
    Output::new(
        vec![format!(
            "pitch {} {} {}",
            pitch.id,
            pitch.status.as_str(),
            pitch.title
        )],
        json!({
            "id": pitch.id.to_string(),
            "state": pitch.status.as_str(),
            "title": pitch.title,
            "problem": pitch.problem,
            "appetite": pitch.appetite,
            "tickets": pitch.tickets.iter().map(ToString::to_string).collect::<Vec<_>>(),
        }),
    )
}

fn ticket_of(input: &str) -> Result<TicketId, Failure> {
    match shown::parse_any(input)? {
        EntityId::Ticket(id) => Ok(id),
        other => Err(Failure::new(
            "cannot answer a request",
            format!("{other} is not a ticket"),
            Some(FIX.to_owned()),
        )
        .usage_error()),
    }
}

pub fn new(
    title: &str,
    problem: &str,
    tickets: &[String],
    research: &[String],
    initiative: Option<&str>,
) -> Result<Output> {
    let what = "cannot write a pitch";
    // Checked before an identifier is allocated, which a refusal would burn.
    Pitch::check(title, problem)
        .map_err(|err| Failure::new(what, err, Some(FIX.to_owned())).usage_error())?;
    let tickets = tickets
        .iter()
        .map(|input| ticket_of(input))
        .collect::<Result<Vec<_>, _>>()?;
    let research = research
        .iter()
        .map(|input| shown::parse::<ResearchId>(input, EntityKind::Research))
        .collect::<Result<Vec<_>, _>>()?;
    let initiative = initiative
        .map(|input| shown::parse::<InitiativeId>(input, EntityKind::Initiative))
        .transpose()?;
    let actor = role_of(Actor::from_env()?);
    let store = crate::init::open()?;
    let writer = writer(&store)?;
    let pitch = retried(what, "minifactory pitch list", || {
        let id = writer.allocate::<PitchId>(actor)?;
        let pitch = Pitch::new(
            id,
            title,
            problem,
            research.clone(),
            tickets.clone(),
            initiative,
        )
        .map_err(|err| Failure::new(what, err, Some(FIX.to_owned())))?;
        writer.append::<Pitch>(id, None, &Record::Created(pitch.clone()), actor)?;
        Ok(pitch)
    })?;
    let mut output = written(&pitch);
    output.push_line(format!("next minifactory pitch explore {}", pitch.id));
    Ok(output)
}

fn moved(input: &str, verb: &str, make: impl Fn(PitchId) -> PitchEvent) -> Result<Output> {
    let actor = Actor::from_env()?;
    let id: PitchId = shown::parse(input, EntityKind::Pitch)?;
    let event = Record::Event(make(id));
    let after = crate::delivery::move_of::<Pitch>(actor, id, EntityKind::Pitch, verb, &event)?;
    Ok(written(&after))
}

pub fn explore(input: &str) -> Result<Output> {
    moved(input, "explore", |pitch| PitchEvent::Explored { pitch })
}

pub fn shape(input: &str, shape: &Shape) -> Result<Output> {
    moved(input, "shape", |pitch| PitchEvent::Shaped {
        pitch,
        shape: shape.clone(),
    })
}

pub fn drop(input: &str, reason: &str) -> Result<Output> {
    moved(input, "drop", |pitch| PitchEvent::Dropped {
        pitch,
        reason: reason.to_owned(),
    })
}

/// `pitch bet`: proposes the decision whose acceptance is the bet. Only a shaped pitch is
/// bet on, and `into` must be an active delivery: the server refuses both, and this says so
/// before a number is allocated.
pub fn bet(input: &str, into: Option<&str>, size: Size) -> Result<Output> {
    let id: PitchId = shown::parse(input, EntityKind::Pitch)?;
    let what = format!("cannot bet on {id}");
    let into: Option<DeliveryId> = into
        .map(|input| shown::parse(input, EntityKind::Delivery))
        .transpose()?;
    let actor = role_of(Actor::from_env()?);
    let store = crate::init::open()?;
    let writer = writer(&store)?;
    let fix = format!("minifactory show {id}");
    let decision = retried(&what, &fix, || {
        let Some(entry) = writer.store().read::<Pitch>(id)? else {
            return Err(shown::missing(&id, EntityKind::Pitch).into());
        };
        let pitch = entry.snapshot;
        if pitch.status != PitchStatus::Shaped {
            return Err(Failure::new(
                &what,
                format!("it is {}, and only a shaped pitch is bet on", pitch.status),
                Some(fix.clone()),
            )
            .into());
        }
        let number = writer.allocate::<DecisionId>(actor)?;
        let heading: String = format!("Bet on {id}: {}", pitch.title)
            .chars()
            .take(minifactory_model::note::MAX_TITLE_CHARS)
            .collect();
        let template = Template {
            kind: DecisionKind::Product,
            decided: format!("Bet {} on {id}: {}", pitch.appetite, pitch.title),
            gain: pitch.problem.clone(),
            risk: if pitch.rabbit_holes.trim().is_empty() {
                "none named in the pitch".to_owned()
            } else {
                pitch.rabbit_holes.clone()
            },
            size,
            size_means: String::new(),
            review_if: format!(
                "the appetite of {} is spent before it ships",
                pitch.appetite
            ),
            from: id.to_string(),
        };
        let decision = Decision::new(number, heading)
            .with_body(pitch.solution.clone())
            .with_template(template)
            .authorizing(Authorizes::Bet { pitch: id, into });
        writer.append::<Decision>(number, None, &Record::Created(decision.clone()), actor)?;
        Ok(decision)
    })?;
    Ok(crate::delivery::planned(&id, &decision))
}

pub fn list(state: Option<&str>, json: bool) -> Result<Output> {
    crate::read::list(EntityKind::Pitch, state, None, json)
}

pub fn show(input: &str) -> Result<Output> {
    let id: PitchId = shown::parse(input, EntityKind::Pitch)?;
    crate::read::show(&id.to_string())
}
