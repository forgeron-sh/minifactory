//! The judge: a write applied to the current snapshots with the model, before anything is
//! written. It calls the checks the git store runs (`refused_by_append`, `refused_for`,
//! `written_alone`, `Board::apply`) rather than copying them, so the server refuses
//! exactly what the store refuses (DEC-0104). No I/O: the writer reads the snapshots
//! and writes what the judge returns.

use minifactory_model::alert::Alert;
use minifactory_model::architecture::Architecture;
use minifactory_model::bench::Bench;
use minifactory_model::debt::Debt;
use minifactory_model::defect::Defect;
use minifactory_model::plain_note::Note;
use minifactory_model::product::Product;
use minifactory_model::research::Research;
use minifactory_model::risk::Risk;
use minifactory_model::stored::{Record, RecordOf, Stored, change_refused_for};
use minifactory_model::trap::Trap;
use minifactory_model::{
    Authorizes, Board, Change, Decision, DecisionEvent, Delivery, DeliveryEvent, Drive, EntityId,
    FixSnapshot, Group, Initiative, MilestoneSnapshot, MissionSnapshot, NumberedId, Question,
    Refusal, Role, Session, Snapshot, SnapshotIssue, StrategicEvent, StrategicInitiative, Ticket,
};
use minifactory_protocol::{Definition, Entity, Event, Recorded};
use thiserror::Error;

/// Why the judge refuses a write. The messages are the git store's, with the entity's
/// identifier where the store names its ref.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum JudgeError {
    /// A record that cannot be written by this path, or follow what it is given.
    #[error("{id}: {reason}")]
    Wrong { id: EntityId, reason: &'static str },
    /// The model refuses the event.
    #[error(transparent)]
    Refused(#[from] Refusal),
    /// The snapshot after the record is not one the fold could produce.
    #[error("{id}: {issue}")]
    Invalid { id: EntityId, issue: SnapshotIssue },
    /// A record of a mission's flow, written alone.
    #[error("{id}: a flow record is written with write_group, on its mission's board")]
    NeedsGroup { id: EntityId },
    /// A change of a group to an entity that is not on the board.
    #[error("{id} does not exist")]
    Missing { id: EntityId },
}

/// The record's checks that hold whatever snapshot it follows, then its snapshot after
/// it, validated, then whether it may be written alone: the order of the store's
/// `append`, so a record refused for two reasons gets the store's refusal.
fn judge<S: Stored>(
    id: EntityId,
    current: Option<&S>,
    record: &RecordOf<S>,
    actor: Role,
) -> Result<S, JudgeError> {
    if let Some(reason) = S::refused_by_append(record) {
        return Err(JudgeError::Wrong { id, reason });
    }
    if let Some(reason) = S::refused_for(record, actor) {
        return Err(JudgeError::Wrong { id, reason });
    }
    let snapshot = match (current, record) {
        (None, Record::Created(definition)) => S::create(definition.clone()),
        (Some(current), Record::Event(event)) => current.apply(event)?,
        (None, Record::Event(_)) => {
            return Err(JudgeError::Wrong {
                id,
                reason: "an event needs the head it follows",
            });
        }
        (Some(_), Record::Created(_)) => {
            return Err(JudgeError::Wrong {
                id,
                reason: "a creation follows no head",
            });
        }
    };
    snapshot
        .validate()
        .map_err(|issue| JudgeError::Invalid { id, issue })?;
    if !S::written_alone(record) {
        return Err(JudgeError::NeedsGroup { id });
    }
    Ok(snapshot)
}

/// Calls `$then` with the `Stored` type of each kind, with every kind listed so a kind
/// added to the protocol fails to compile here until it is judged.
macro_rules! by_kind {
    ($macro:ident) => {
        $macro! {
            Mission: MissionSnapshot,
            Milestone: MilestoneSnapshot,
            Fix: FixSnapshot,
            Decision: Decision,
            Drive: Drive,
            Session: Session,
            Question: Question,
            Debt: Debt,
            Defect: Defect,
            Risk: Risk,
            Note: Note,
            Trap: Trap,
            Alert: Alert,
            Initiative: Initiative,
            Delivery: Delivery,
            StrategicInitiative: StrategicInitiative,
            Ticket: Ticket,
            Product: Product,
            Research: Research,
            Bench: Bench,
            Architecture: Architecture,
        }
    };
}

macro_rules! create_fn {
    ($($variant:ident: $snapshot:ty),+ $(,)?) => {
        /// The snapshot a creation makes, or why it is refused.
        pub fn create(definition: &Definition, actor: Role) -> Result<Entity, JudgeError> {
            let id = definition.id();
            match definition {
                $(Definition::$variant(definition) => {
                    let record: RecordOf<$snapshot> = Record::Created(definition.clone());
                    judge::<$snapshot>(id, None, &record, actor).map(Entity::$variant)
                })+
            }
        }
    };
}
by_kind!(create_fn);

macro_rules! append_fn {
    ($($variant:ident: $snapshot:ty),+ $(,)?) => {
        /// The snapshot after one event on `current`, or why it is refused.
        pub fn append(current: &Entity, event: &Event, actor: Role) -> Result<Entity, JudgeError> {
            let id = current.id();
            match (current, event) {
                $((Entity::$variant(current), Event::$variant(event)) => {
                    let record: RecordOf<$snapshot> = Record::Event(event.clone());
                    judge::<$snapshot>(id, Some(current), &record, actor).map(Entity::$variant)
                })+
                $((Entity::$variant(_), _) => Err(JudgeError::Wrong {
                    id,
                    reason: "the event is of another kind of entity",
                }),)+
            }
        }
    };
}
by_kind!(append_fn);

macro_rules! replay_fn {
    ($($variant:ident: $snapshot:ty),+ $(,)?) => {
        /// The snapshot after a record already judged when it was written, for an import:
        /// the model's fold and its validation, without the checks of who may write it
        /// (the writer's own actors are kept) or of how it may be written (a group's
        /// records are written alone here, one by one).
        pub fn replay(
            id: EntityId,
            current: Option<&Entity>,
            record: &Recorded,
        ) -> Result<Entity, JudgeError> {
            match (current, record) {
                $((None, Recorded::Created(Definition::$variant(definition))) => {
                    let snapshot = <$snapshot as Stored>::create(definition.clone());
                    snapshot
                        .validate()
                        .map_err(|issue| JudgeError::Invalid { id, issue })?;
                    Ok(Entity::$variant(snapshot))
                })+
                $((Some(Entity::$variant(current)), Recorded::Event(Event::$variant(event))) => {
                    let snapshot = current.apply(event)?;
                    snapshot
                        .validate()
                        .map_err(|issue| JudgeError::Invalid { id, issue })?;
                    Ok(Entity::$variant(snapshot))
                })+
                (Some(_), Recorded::Created(_)) => Err(JudgeError::Wrong {
                    id,
                    reason: "a creation follows no head",
                }),
                (Some(_), Recorded::Event(_)) => Err(JudgeError::Wrong {
                    id,
                    reason: "the event is of another kind of entity",
                }),
                (None, Recorded::Event(_)) => Err(JudgeError::Wrong {
                    id,
                    reason: "an event needs the head it follows",
                }),
            }
        }
    };
}
by_kind!(replay_fn);

/// A drive cleaned: the one event `append` refuses, since only the clean that checked the
/// missions owning the drive may write it (DEC-0014).
pub fn cleaned(
    current: &Entity,
    at: minifactory_model::Timestamp,
    actor: Role,
) -> Result<Entity, JudgeError> {
    let id = current.id();
    let Entity::Drive(drive) = current else {
        return Err(JudgeError::Wrong {
            id,
            reason: "only a drive is cleaned",
        });
    };
    let event = minifactory_model::DriveEvent::Cleaned { at };
    let record: RecordOf<Drive> = Record::Event(event.clone());
    if let Some(reason) = Drive::refused_for(&record, actor) {
        return Err(JudgeError::Wrong { id, reason });
    }
    let snapshot = drive.apply(&event)?;
    snapshot
        .validate()
        .map_err(|issue| JudgeError::Invalid { id, issue })?;
    Ok(Entity::Drive(snapshot))
}

/// The `draft → planned` move that accepting `decision` makes, if it is a plan decision
/// (DEC-0068): the record it authorizes and the event to append to it.
pub fn plan_move(decision: &Decision, event: &Event) -> Option<(EntityId, Event)> {
    if !matches!(event, Event::Decision(DecisionEvent::Accepted { .. })) {
        return None;
    }
    let authorizes = decision.authorizes?;
    let moved = match authorizes {
        Authorizes::Delivery(delivery) => Event::Delivery(DeliveryEvent::Planned {
            delivery,
            decision: decision.id,
        }),
        Authorizes::StrategicInitiative(initiative) => {
            Event::StrategicInitiative(StrategicEvent::Planned {
                initiative,
                decision: decision.id,
            })
        }
    };
    Some((authorizes.entity(), moved))
}

macro_rules! numbered_fn {
    ($($variant:ident: $snapshot:ty),+ $(,)?) => {
        /// The definition under the number `number` of its kind, as the writer allocates it.
        pub fn numbered(definition: Definition, number: u32) -> Definition {
            match definition {
                $(Definition::$variant(definition) => Definition::$variant(
                    <$snapshot as Stored>::numbered(
                        definition,
                        <<$snapshot as Stored>::Id as NumberedId>::from_number(number),
                    ),
                ),)+
            }
        }
    };
}
by_kind!(numbered_fn);

/// One record a group writes, and the entity's snapshot after it.
#[derive(Debug, Clone, PartialEq)]
pub struct GroupRecord {
    pub id: EntityId,
    pub record: Recorded,
    pub entity: Entity,
}

/// The snapshots of a group's entities as the group goes, keyed by entity.
#[derive(Default)]
struct Chains {
    records: Vec<GroupRecord>,
}

impl Chains {
    fn last(&self, id: EntityId) -> Option<&Entity> {
        self.records
            .iter()
            .rev()
            .find(|written| written.id == id)
            .map(|written| &written.entity)
    }
}

/// The records of a group on `board`, in the order of its changes, each with its
/// entity's snapshot after it; or why the group is refused. The board applies the group
/// first, with every rule between entities, as the store's `write_group` does; then each
/// change is applied to its entity and validated, as the store writes each commit.
pub fn group(board: &Board, group: &Group, actor: Role) -> Result<Vec<GroupRecord>, JudgeError> {
    for change in group.changes() {
        if let Some(reason) = change_refused_for(change, actor) {
            return Err(JudgeError::Wrong {
                id: change.entity(),
                reason,
            });
        }
    }
    board.apply(group)?;
    let mut chains = Chains::default();
    for change in group.changes() {
        let id = change.entity();
        let current = chains.last(id).cloned();
        let (record, entity) = match change {
            Change::Mission(event) => {
                let current = match current {
                    Some(Entity::Mission(snapshot)) => snapshot,
                    Some(_) | None => board.mission().clone(),
                };
                if current.mission.id != event.mission() {
                    return Err(JudgeError::Missing { id });
                }
                let after = step(id, &current, event)?;
                (
                    Recorded::Event(Event::Mission(event.clone())),
                    Entity::Mission(after),
                )
            }
            Change::Milestone(event) => {
                let current = match current {
                    Some(Entity::Milestone(snapshot)) => snapshot,
                    Some(_) | None => board
                        .milestone(event.milestone())
                        .cloned()
                        .ok_or(JudgeError::Missing { id })?,
                };
                let after = step(id, &current, event)?;
                (
                    Recorded::Event(Event::Milestone(event.clone())),
                    Entity::Milestone(after),
                )
            }
            Change::Fix(event) => {
                let current = match current {
                    Some(Entity::Fix(snapshot)) => snapshot,
                    Some(_) | None => board
                        .fix(event.item())
                        .cloned()
                        .ok_or(JudgeError::Missing { id })?,
                };
                let after = step(id, &current, event)?;
                (
                    Recorded::Event(Event::Fix(event.clone())),
                    Entity::Fix(after),
                )
            }
            Change::NewFix(item) => {
                if current.is_some() || board.fix(item.id).is_some() {
                    return Err(JudgeError::Wrong {
                        id,
                        reason: "a creation follows no head",
                    });
                }
                let created = <FixSnapshot as Stored>::create(item.clone());
                created
                    .validate()
                    .map_err(|issue| JudgeError::Invalid { id, issue })?;
                (
                    Recorded::Created(Definition::Fix(item.clone())),
                    Entity::Fix(created),
                )
            }
        };
        chains.records.push(GroupRecord { id, record, entity });
    }
    Ok(chains.records)
}

/// One event of a group on its entity, validated.
fn step<S: Snapshot>(id: EntityId, current: &S, event: &S::Event) -> Result<S, JudgeError> {
    let after = current.apply(event)?;
    after
        .validate()
        .map_err(|issue| JudgeError::Invalid { id, issue })?;
    Ok(after)
}

/// Whether `drive` is the one the model makes for the mission or session `owner` creates
/// with it, as the git store checks it.
pub fn owned_drive(owner: &Definition, drive: &Drive) -> Result<(), JudgeError> {
    match owner {
        Definition::Mission(mission) => {
            if mission.drive != Some(drive.id) {
                return Err(JudgeError::Wrong {
                    id: EntityId::Mission(mission.id),
                    reason: "the mission does not name the drive created with it as its own",
                });
            }
            if *drive != Drive::for_mission(drive.id, mission.id) {
                return Err(JudgeError::Wrong {
                    id: EntityId::Drive(drive.id),
                    reason: "the drive created with a mission is the one Drive::for_mission makes for it",
                });
            }
        }
        Definition::Session(session) => {
            if *drive
                != Drive::for_session(drive.id, session.id.to_string(), session.id, session.role)
            {
                return Err(JudgeError::Wrong {
                    id: EntityId::Drive(drive.id),
                    reason: "the drive created with a session is the one Drive::for_session makes for it",
                });
            }
        }
        Definition::Milestone(_)
        | Definition::Fix(_)
        | Definition::Decision(_)
        | Definition::Drive(_)
        | Definition::Question(_)
        | Definition::Debt(_)
        | Definition::Defect(_)
        | Definition::Risk(_)
        | Definition::Note(_)
        | Definition::Trap(_)
        | Definition::Alert(_)
        | Definition::Initiative(_)
        | Definition::Delivery(_)
        | Definition::StrategicInitiative(_)
        | Definition::Ticket(_)
        | Definition::Product(_)
        | Definition::Research(_)
        | Definition::Bench(_)
        | Definition::Architecture(_) => {
            return Err(JudgeError::Wrong {
                id: owner.id(),
                reason: "only a mission or a session is created with a drive",
            });
        }
    }
    Ok(())
}

/// Whether `drive` is the one the model makes for initiative `initiative`.
pub fn initiative_drive(
    initiative: minifactory_model::InitiativeId,
    drive: &Drive,
) -> Result<(), JudgeError> {
    if *drive == Drive::for_initiative(drive.id, initiative) {
        Ok(())
    } else {
        Err(JudgeError::Wrong {
            id: EntityId::Drive(drive.id),
            reason: "the drive created with an initiative is the one Drive::for_initiative makes for it",
        })
    }
}

/// The Settings the rows of `settings_events` fold to, in order. A row that sets a fixed
/// gate to anything but `human` can only come from a hand edit: it is skipped, so the gate
/// reads as `human` (DEC-0074). Any other row that no longer applies is the server's
/// failure to answer.
pub(crate) fn fold_settings(
    rows: &[String],
) -> Result<minifactory_model::Settings, minifactory_protocol::Refusal> {
    use minifactory_model::SettingsRefusal;
    let internal = |err: &dyn std::fmt::Display| {
        minifactory_protocol::Refusal::internal(format!("a settings event: {err}"))
    };
    let mut settings = minifactory_model::Settings::default();
    for row in rows {
        let event: minifactory_model::SettingsEvent =
            serde_json::from_str(row).map_err(|err| internal(&err))?;
        match settings.apply(&event) {
            Ok(next) => settings = next,
            Err(SettingsRefusal::FixedGate { .. }) => {}
            Err(
                err @ (SettingsRefusal::NotHuman { .. }
                | SettingsRefusal::OutOfRange { .. }
                | SettingsRefusal::UnknownResearchPeriod { .. }),
            ) => {
                return Err(internal(&err));
            }
        }
    }
    Ok(settings)
}

#[cfg(test)]
mod tests;
