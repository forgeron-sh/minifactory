//! One enum per family of entity messages, one variant per kind the model stores. They
//! are written by one macro from the list of `Stored` types, so a kind added to the
//! model is one more line here and nothing else (DEC-0105).

use minifactory_model::alert::Alert;
use minifactory_model::architecture::Architecture;
use minifactory_model::bench::Bench;
use minifactory_model::debt::Debt;
use minifactory_model::defect::Defect;
use minifactory_model::plain_note::Note;
use minifactory_model::product::Product;
use minifactory_model::research::Research;
use minifactory_model::risk::Risk;
use minifactory_model::stored::Stored;
use minifactory_model::trap::Trap;
use minifactory_model::{
    Decision, Delivery, Drive, EntityId, EntityKind, FixSnapshot, Initiative, MilestoneSnapshot,
    MissionSnapshot, Question, Session, Snapshot, StrategicInitiative, Ticket,
};
use serde::{Deserialize, Serialize};

macro_rules! kinds {
    ($($variant:ident: $snapshot:ty),+ $(,)?) => {
        /// A kind of entity, as a client names it.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(rename_all = "snake_case")]
        pub enum Kind {
            $($variant,)+
        }

        impl Kind {
            pub const ALL: [Kind; 21] = [$(Kind::$variant,)+];

            pub const fn entity_kind(self) -> EntityKind {
                match self {
                    $(Kind::$variant => EntityKind::$variant,)+
                }
            }

            pub const fn of(kind: EntityKind) -> Self {
                match kind {
                    $(EntityKind::$variant => Kind::$variant,)+
                }
            }
        }

        /// What creates an entity: its definition, as the author writes it.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
        #[serde(tag = "kind", content = "definition", rename_all = "snake_case")]
        pub enum Definition {
            $($variant(<$snapshot as Stored>::Definition),)+
        }

        impl Definition {
            pub const fn kind(&self) -> Kind {
                match self {
                    $(Definition::$variant(_) => Kind::$variant,)+
                }
            }

            /// The identifier the definition names.
            pub fn id(&self) -> EntityId {
                match self {
                    $(Definition::$variant(definition) => {
                        EntityId::$variant(<$snapshot as Stored>::definition_id(definition))
                    })+
                }
            }
        }

        /// One event of the model on one entity.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
        #[serde(tag = "kind", content = "event", rename_all = "snake_case")]
        pub enum Event {
            $($variant(<$snapshot as Snapshot>::Event),)+
        }

        impl Event {
            pub const fn kind(&self) -> Kind {
                match self {
                    $(Event::$variant(_) => Kind::$variant,)+
                }
            }
        }

        /// The snapshot of one entity.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
        #[serde(tag = "kind", content = "snapshot", rename_all = "snake_case")]
        pub enum Entity {
            $($variant($snapshot),)+
        }

        impl Entity {
            pub const fn kind(&self) -> Kind {
                match self {
                    $(Entity::$variant(_) => Kind::$variant,)+
                }
            }

            pub fn id(&self) -> EntityId {
                match self {
                    $(Entity::$variant(snapshot) => EntityId::$variant(Stored::id(snapshot)),)+
                }
            }
        }
    };
}

kinds! {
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

/// One record of an entity's history: its creation, then each event.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[expect(
    clippy::large_enum_variant,
    reason = "a record is built once and written once; boxing would change every caller for no gain"
)]
pub enum Recorded {
    Created(Definition),
    Event(Event),
}

impl Recorded {
    pub const fn kind(&self) -> Kind {
        match self {
            Recorded::Created(definition) => definition.kind(),
            Recorded::Event(event) => event.kind(),
        }
    }
}
