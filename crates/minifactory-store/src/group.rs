//! Writing a group of changes over several entities, all or none (DEC-0009).

use std::collections::BTreeMap;

use minifactory_model::{
    Change, EntityId, FixSnapshot, Group, MilestoneSnapshot, MissionEvent, MissionId,
    MissionSnapshot, Role,
};

use crate::layout;
use crate::read::BoardRead;
use crate::write::Move;
use crate::{Head, Store, StoreError};
use minifactory_model::stored::{Record, RecordOf, Stored};

/// The commits written so far for one entity of a group.
struct Chain<S> {
    /// The head read, which its ref must still hold; `None` for an entity the group
    /// creates.
    expected: Option<Head>,
    tip: Head,
    snapshot: S,
}

/// Each entity's chain, keyed by identifier.
type Chains<S> = BTreeMap<<S as Stored>::Id, Chain<S>>;

impl Store {
    /// Writes one record of a group on top of what the group already wrote for the
    /// entity, or on top of the board's snapshot and the head it was read at.
    fn chain<S: Stored>(
        &self,
        chains: &mut Chains<S>,
        id: S::Id,
        start: Option<(Head, &S)>,
        record: &RecordOf<S>,
        actor: Role,
    ) -> Result<(), StoreError> {
        let reference = layout::ref_of(id);
        let (expected, parent, snapshot) = match (chains.get(&id), record) {
            (Some(chain), Record::Event(event)) => (
                chain.expected,
                Some(chain.tip),
                chain.snapshot.apply(event)?,
            ),
            (None, Record::Event(event)) => {
                let (head, snapshot) = start.ok_or(StoreError::Missing {
                    reference: reference.clone(),
                })?;
                self.check_linear(&reference, head)?;
                (Some(head), Some(head), snapshot.apply(event)?)
            }
            (None, Record::Created(definition)) if S::definition_id(definition) == id => {
                (None, None, S::create(definition.clone()))
            }
            (None, Record::Created(_)) => {
                return Err(StoreError::WrongRecord {
                    reference,
                    reason: "the creation names another entity",
                });
            }
            (Some(_), Record::Created(_)) => {
                return Err(StoreError::WrongRecord {
                    reference,
                    reason: "a creation follows no head",
                });
            }
        };
        snapshot.validate().map_err(|issue| StoreError::Invalid {
            reference: reference.clone(),
            issue,
        })?;
        let tip = self.write_record(id, parent, record, &snapshot, actor)?;
        chains.insert(
            id,
            Chain {
                expected,
                tip,
                snapshot,
            },
        );
        Ok(())
    }

    /// Writes a group of changes, such as the last milestone done with the review
    /// request, on the board `read`. The board applies the group first, with every rule
    /// that spans entities, and its refusal is returned with nothing moved, as is a new
    /// fix item whose identifier was never allocated. Each change
    /// becomes a commit on its entity's ref, and every ref moves in one transaction that
    /// expects the head the board was read at: a conflict on any of them leaves all of
    /// them as they were. The refs move under the store-wide lock, so a push never
    /// sends part of the group. Returns the board after the group, with the new heads.
    pub fn write_group(
        &self,
        read: &BoardRead,
        group: &Group,
        actor: Role,
    ) -> Result<BoardRead, StoreError> {
        let _held = self.lock()?;
        self.write_group_held(read, group, actor)
    }

    /// [`Store::write_group`] by a caller that already holds the store-wide lock.
    pub(crate) fn write_group_held(
        &self,
        read: &BoardRead,
        group: &Group,
        actor: Role,
    ) -> Result<BoardRead, StoreError> {
        // Before the model, as `append` checks a record's gate before applying it.
        for change in group.changes() {
            if let Some(reason) = minifactory_model::stored::change_refused_for(change, actor) {
                return Err(StoreError::WrongRecord {
                    reference: layout::entity_ref(change.entity()),
                    reason,
                });
            }
        }
        let after = read.board().apply(group)?;
        // After the model, so its refusal is the one reported.
        if let Some(mission) = advanced(group)
            && let Some(reference) = self.unreadable_items(mission)?.into_iter().next()
        {
            return Err(StoreError::UnreadableItem { reference, mission });
        }
        let board = read.board();
        let mut missions: Chains<MissionSnapshot> = BTreeMap::new();
        let mut milestones: Chains<MilestoneSnapshot> = BTreeMap::new();
        let mut fixes: Chains<FixSnapshot> = BTreeMap::new();
        for change in group.changes() {
            let entity = change.entity();
            let head = read.head(entity);
            match change {
                Change::Mission(event) => {
                    let id = event.mission();
                    let start = head.map(|head| (head, board.mission()));
                    self.chain(
                        &mut missions,
                        id,
                        start,
                        &Record::Event(event.clone()),
                        actor,
                    )?;
                }
                Change::Milestone(event) => {
                    let id = event.milestone();
                    let start = head.zip(board.milestone(id));
                    self.chain(
                        &mut milestones,
                        id,
                        start,
                        &Record::Event(event.clone()),
                        actor,
                    )?;
                }
                Change::Fix(event) => {
                    let id = event.item();
                    let start = head.zip(board.fix(id));
                    self.chain(&mut fixes, id, start, &Record::Event(event.clone()), actor)?;
                }
                Change::NewFix(item) => {
                    self.check_allocated(item.id)?;
                    self.chain(
                        &mut fixes,
                        item.id,
                        None,
                        &Record::Created(item.clone()),
                        actor,
                    )?;
                }
            }
        }

        let mut moves = Vec::new();
        let mut heads = Vec::new();
        collect(&missions, EntityId::Mission, &mut moves, &mut heads);
        collect(&milestones, EntityId::Milestone, &mut moves, &mut heads);
        collect(&fixes, EntityId::Fix, &mut moves, &mut heads);
        self.transact(&moves)?;
        Ok(read.after(after, heads))
    }
}

/// The mission a group moves past its items, if it does: a review request, a verdict or
/// a resolution. A board that misses an item would let these through as if it were done.
fn advanced(group: &Group) -> Option<MissionId> {
    group.changes().iter().find_map(|change| match change {
        Change::Mission(
            event @ (MissionEvent::ReviewRequested { .. }
            | MissionEvent::Verdict { .. }
            | MissionEvent::Resolved { .. }),
        ) => Some(event.mission()),
        Change::Mission(
            MissionEvent::Validated { .. }
            | MissionEvent::Started { .. }
            // The server's own steps: they move no item either.
            | MissionEvent::ChangeOpened { .. }
            | MissionEvent::ChecksRecorded { .. }
            | MissionEvent::ChecksPassed { .. }
            | MissionEvent::HumanRequested { .. }
            | MissionEvent::HumanApproved { .. }
            | MissionEvent::Held { .. }
            | MissionEvent::Released { .. }
            | MissionEvent::Abandoned { .. }
            // A conflict sends a done mission back to work: it passes no item.
            | MissionEvent::Conflicted { .. },
        )
        | Change::Milestone(_)
        | Change::Fix(_)
        | Change::NewFix(_) => None,
    })
}

fn collect<S: Stored>(
    chains: &Chains<S>,
    entity: fn(S::Id) -> EntityId,
    moves: &mut Vec<Move>,
    heads: &mut Vec<(EntityId, Head)>,
) {
    for (id, chain) in chains {
        moves.push(Move {
            reference: layout::ref_of(*id),
            expected: chain.expected,
            new: chain.tip,
        });
        heads.push((entity(*id), chain.tip));
    }
}
