//! What an entity's ref holds: a record per commit and the snapshot after it.

use minifactory_model::{
    Decision, DecisionId, Drive, DriveId, FixId, FixItem, FixSnapshot, Milestone, MilestoneId,
    MilestoneSnapshot, Mission, MissionId, MissionSnapshot, NumberedId, Snapshot,
};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

/// The `event.json` of a commit. The first commit of a ref creates the entity from its
/// definition, which is what the author writes; every later one is an event of the
/// model, so the parent chain is the entity's history.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Record<D, E> {
    Created(D),
    Event(E),
}

/// The record type of an entity's ref.
pub type RecordOf<S> = Record<<S as Stored>::Definition, <S as Snapshot>::Event>;

/// A snapshot of the model that lives in a ref of its own.
pub trait Stored:
    Snapshot<Event: Serialize + DeserializeOwned> + Serialize + DeserializeOwned
{
    type Id: NumberedId;
    type Definition: Clone + Serialize + DeserializeOwned;

    fn id(&self) -> Self::Id;

    fn definition_id(definition: &Self::Definition) -> Self::Id;

    /// The snapshot right after creation, before any event.
    fn create(definition: Self::Definition) -> Self;
}

impl Stored for MissionSnapshot {
    type Id = MissionId;
    type Definition = Mission;

    fn id(&self) -> MissionId {
        self.mission.id
    }

    fn definition_id(definition: &Mission) -> MissionId {
        definition.id
    }

    fn create(definition: Mission) -> Self {
        Self::new(definition)
    }
}

impl Stored for MilestoneSnapshot {
    type Id = MilestoneId;
    type Definition = Milestone;

    fn id(&self) -> MilestoneId {
        self.milestone.id
    }

    fn definition_id(definition: &Milestone) -> MilestoneId {
        definition.id
    }

    fn create(definition: Milestone) -> Self {
        Self::new(definition)
    }
}

impl Stored for FixSnapshot {
    type Id = FixId;
    type Definition = FixItem;

    fn id(&self) -> FixId {
        self.item.id
    }

    fn definition_id(definition: &FixItem) -> FixId {
        definition.id
    }

    fn create(definition: FixItem) -> Self {
        Self::new(definition)
    }
}

impl Stored for Decision {
    type Id = DecisionId;
    type Definition = Decision;

    fn id(&self) -> DecisionId {
        self.id
    }

    fn definition_id(definition: &Decision) -> DecisionId {
        definition.id
    }

    /// A decision is created proposed whatever its definition says: only an event, which
    /// the CLI lets a human alone send, accepts it.
    fn create(definition: Decision) -> Self {
        Decision::new(definition.id, definition.title)
    }
}

impl Stored for Drive {
    type Id = DriveId;
    type Definition = Drive;

    fn id(&self) -> DriveId {
        self.id
    }

    fn definition_id(definition: &Drive) -> DriveId {
        definition.id
    }

    fn create(definition: Drive) -> Self {
        definition
    }
}
