//! What is stored of an entity: a record per write and the snapshot after it, and the
//! checks every writer runs before writing one. They do no I/O, so the git store and
//! the server call the same ones (DEC-0104).

use crate::alert::{Alert, AlertStatus};
use crate::debt::{Debt, DebtStatus};
use crate::defect::{Defect, DefectStatus};
use crate::plain_note::{Note, NoteStatus};
use crate::risk::{Risk, RiskStatus};
use crate::trap::{Trap, TrapStatus};
use crate::{AlertId, DebtId, DefectId, NoteId, RiskId, TrapId};
use crate::{
    Decision, DecisionId, Drive, DriveEvent, DriveId, FixId, FixItem, FixSnapshot, Initiative,
    InitiativeEvent, InitiativeId, InitiativeStatus, Milestone, MilestoneId, MilestoneSnapshot,
    Mission, MissionId, MissionSnapshot, NumberedId, Question, QuestionId, Role, Session,
    SessionId, Snapshot,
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

/// A snapshot of the model that is stored as an entity of its own.
///
/// Only the model's fourteen types implement it. A writer trusts `written_alone`, `create`
/// and the snapshot's `apply` to keep a board's records off the per-entity path, so a
/// caller's own type would let it write what `Board::apply` refuses:
///
/// ```compile_fail,E0277
/// use minifactory_model::stored::{RecordOf, Stored};
/// use minifactory_model::{
///     Milestone, MilestoneId, MilestoneSnapshot, Refusal, Snapshot, SnapshotIssue,
/// };
/// use serde::{Deserialize, Serialize};
///
/// #[derive(Clone, Serialize, Deserialize)]
/// #[serde(transparent)]
/// struct Bypass(MilestoneSnapshot);
///
/// impl Snapshot for Bypass {
///     type Event = <MilestoneSnapshot as Snapshot>::Event;
///     fn apply(&self, event: &Self::Event) -> Result<Self, Refusal> {
///         self.0.apply(event).map(Bypass)
///     }
///     fn validate(&self) -> Result<(), SnapshotIssue> {
///         self.0.validate()
///     }
/// }
///
/// impl Stored for Bypass {
///     type Id = MilestoneId;
///     type Definition = Milestone;
///     fn id(&self) -> MilestoneId {
///         self.0.milestone.id
///     }
///     fn definition_id(definition: &Milestone) -> MilestoneId {
///         definition.id
///     }
///     fn numbered(definition: Milestone, id: MilestoneId) -> Milestone {
///         Milestone { id, ..definition }
///     }
///     fn create(definition: Milestone) -> Self {
///         Bypass(MilestoneSnapshot::new(definition))
///     }
///     fn written_alone(_: &RecordOf<Self>) -> bool {
///         true
///     }
/// }
/// ```
pub trait Stored:
    sealed::Sealed + Snapshot<Event: Serialize + DeserializeOwned> + Serialize + DeserializeOwned
{
    type Id: NumberedId;
    type Definition: Clone + Serialize + DeserializeOwned;

    fn id(&self) -> Self::Id;

    fn definition_id(definition: &Self::Definition) -> Self::Id;

    /// The definition under the identifier `id`: a writer that allocates the number in
    /// the transaction that creates (DEC-0104) names the entity itself.
    fn numbered(definition: Self::Definition, id: Self::Id) -> Self::Definition;

    /// The snapshot right after creation, before any event.
    fn create(definition: Self::Definition) -> Self;

    /// Whether a record may be written on its own. A record that changes what a
    /// mission's board decides is written only by a group on that board, so that every
    /// rule between entities applies to it (DEC-0009).
    fn written_alone(record: &RecordOf<Self>) -> bool;

    /// Why `append` refuses the record whatever the snapshot it follows, when a command
    /// of the store writes it by another path or no command writes it. The reason names
    /// the command, if there is one. Nothing is refused by default.
    #[doc(hidden)]
    fn refused_by_append(_: &RecordOf<Self>) -> Option<&'static str> {
        None
    }

    /// Why the record is refused to `actor`, whatever the snapshot it follows: a gate that
    /// belongs to one role. It is checked by every write path, `append` and the commands
    /// of the store alike. Nothing is refused by default.
    #[doc(hidden)]
    fn refused_for(_: &RecordOf<Self>, _: Role) -> Option<&'static str> {
        None
    }
}

/// Public in a private module: callers can name `Stored` but cannot implement it.
mod sealed {
    pub trait Sealed {}

    impl Sealed for crate::MissionSnapshot {}
    impl Sealed for crate::MilestoneSnapshot {}
    impl Sealed for crate::FixSnapshot {}
    impl Sealed for crate::Decision {}
    impl Sealed for crate::Drive {}
    impl Sealed for crate::Session {}
    impl Sealed for crate::Question {}
    impl Sealed for crate::debt::Debt {}
    impl Sealed for crate::defect::Defect {}
    impl Sealed for crate::risk::Risk {}
    impl Sealed for crate::plain_note::Note {}
    impl Sealed for crate::trap::Trap {}
    impl Sealed for crate::alert::Alert {}
    impl Sealed for crate::Initiative {}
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

    fn numbered(definition: Mission, id: MissionId) -> Mission {
        Mission { id, ..definition }
    }

    fn create(definition: Mission) -> Self {
        Self::new(definition)
    }

    /// A mission is created alone; every event of its flow is part of its board.
    fn written_alone(record: &RecordOf<Self>) -> bool {
        match record {
            Record::Created(_) => true,
            Record::Event(_) => false,
        }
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

    fn numbered(definition: Milestone, id: MilestoneId) -> Milestone {
        Milestone { id, ..definition }
    }

    fn create(definition: Milestone) -> Self {
        Self::new(definition)
    }

    /// A milestone is created alone; its steps can start the mission or request its
    /// review.
    fn written_alone(record: &RecordOf<Self>) -> bool {
        match record {
            Record::Created(_) => true,
            Record::Event(_) => false,
        }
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

    fn numbered(definition: FixItem, id: FixId) -> FixItem {
        FixItem { id, ..definition }
    }

    fn create(definition: FixItem) -> Self {
        Self::new(definition)
    }

    /// A fix item comes with the verdict that opens its round, and its last step
    /// requests the review.
    fn written_alone(record: &RecordOf<Self>) -> bool {
        match record {
            Record::Created(_) | Record::Event(_) => false,
        }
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

    fn numbered(definition: Decision, id: DecisionId) -> Decision {
        Decision { id, ..definition }
    }

    /// A decision is created proposed whatever its definition says: only an event, which
    /// the CLI lets a human alone send, accepts it.
    fn create(definition: Decision) -> Self {
        Decision::new(definition.id, definition.title).with_body(definition.body)
    }

    /// A decision belongs to no board.
    fn written_alone(record: &RecordOf<Self>) -> bool {
        match record {
            Record::Created(_) | Record::Event(_) => true,
        }
    }
}

impl Stored for Initiative {
    type Id = InitiativeId;
    type Definition = Initiative;

    fn id(&self) -> InitiativeId {
        self.id
    }

    fn definition_id(definition: &Initiative) -> InitiativeId {
        definition.id
    }

    fn numbered(definition: Initiative, id: InitiativeId) -> Initiative {
        Initiative { id, ..definition }
    }

    /// An initiative is created draft whatever its definition says: only an event, which
    /// the CLI lets a human alone send, moves it.
    fn create(definition: Initiative) -> Self {
        Initiative {
            status: InitiativeStatus::Draft,
            ..definition
        }
    }

    /// An initiative belongs to no board.
    fn written_alone(record: &RecordOf<Self>) -> bool {
        match record {
            Record::Created(_) | Record::Event(_) => true,
        }
    }

    /// The three events are an initiative's human gates (DEC-0010): the model's `apply`
    /// has no actor, so the store holds them. Creating one is open to every role, a draft
    /// waits on the human.
    fn refused_for(record: &RecordOf<Self>, actor: Role) -> Option<&'static str> {
        match record {
            Record::Created(_) => None,
            Record::Event(
                InitiativeEvent::Activated { .. }
                | InitiativeEvent::Done { .. }
                | InitiativeEvent::Abandoned { .. },
            ) if !actor.is_human() => Some(
                "an initiative is activated, finished or abandoned by the human alone (DEC-0010)",
            ),
            Record::Event(
                InitiativeEvent::Activated { .. }
                | InitiativeEvent::Done { .. }
                | InitiativeEvent::Abandoned { .. },
            ) => None,
        }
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

    fn numbered(definition: Drive, id: DriveId) -> Drive {
        Drive { id, ..definition }
    }

    fn create(definition: Drive) -> Self {
        definition
    }

    /// A drive belongs to no board.
    fn written_alone(record: &RecordOf<Self>) -> bool {
        match record {
            Record::Created(_) | Record::Event(_) => true,
        }
    }

    fn refused_by_append(record: &RecordOf<Self>) -> Option<&'static str> {
        match record {
            Record::Created(drive) if drive.cleaned.is_some() => {
                Some("a drive is created before it is cleaned")
            }
            Record::Created(_) => None,
            Record::Event(DriveEvent::Cleaned { .. }) => {
                Some("a drive is cleaned by clean_drive, which checks the missions that own it")
            }
            Record::Event(DriveEvent::CapsChanged { .. }) => None,
        }
    }
}

impl Stored for Session {
    type Id = SessionId;
    type Definition = Session;

    fn id(&self) -> SessionId {
        self.id
    }

    fn definition_id(definition: &Session) -> SessionId {
        definition.id
    }

    fn numbered(definition: Session, id: SessionId) -> Session {
        Session { id, ..definition }
    }

    /// A session is created as it starts, whatever its definition says of later
    /// heartbeats or an end: only events record those (DEC-0016).
    fn create(definition: Session) -> Self {
        Session {
            last_heartbeat: definition.started_at,
            end: None,
            ..definition
        }
    }

    /// A session belongs to no board: it records what runs, not a step of the flow.
    fn written_alone(record: &RecordOf<Self>) -> bool {
        match record {
            Record::Created(_) | Record::Event(_) => true,
        }
    }
}

impl Stored for Question {
    type Id = QuestionId;
    type Definition = Question;

    fn id(&self) -> QuestionId {
        self.id
    }

    fn definition_id(definition: &Question) -> QuestionId {
        definition.id
    }

    fn numbered(definition: Question, id: QuestionId) -> Question {
        Question { id, ..definition }
    }

    /// A question is created as it is asked, whatever its definition says of an answer:
    /// only the event records one (DEC-0017).
    fn create(definition: Question) -> Self {
        Question {
            answer: None,
            ..definition
        }
    }

    /// A question belongs to no board: it waits on the human, not on a step of the flow.
    fn written_alone(record: &RecordOf<Self>) -> bool {
        match record {
            Record::Created(_) | Record::Event(_) => true,
        }
    }
}

/// The `Stored` impl of one of the six note types of DEC-0046, which differ only in their
/// type, identifier and the fields `create` resets.
macro_rules! stored_note {
    ($note:ident, $id:ident, { $($field:ident: $value:expr),+ $(,)? }) => {
        impl Stored for $note {
            type Id = $id;
            type Definition = $note;

            fn id(&self) -> $id {
                self.id
            }

            fn definition_id(definition: &$note) -> $id {
                definition.id
            }

            fn numbered(definition: $note, id: $id) -> $note {
                $note { id, ..definition }
            }

            /// A note is created in its first status, with no claim and no status record,
            /// whatever its definition says: only an event moves it, by a role the model
            /// allows (DEC-0046).
            fn create(definition: $note) -> Self {
                $note {
                    $($field: $value,)+
                    ..definition
                }
            }

            /// A note belongs to no board: it records what an agent or the human saw.
            fn written_alone(record: &RecordOf<Self>) -> bool {
                match record {
                    Record::Created(_) | Record::Event(_) => true,
                }
            }
        }
    };
}

stored_note!(Debt, DebtId, {
    status: DebtStatus::Open,
    claims: Vec::new(),
    record: None,
});
stored_note!(Defect, DefectId, {
    status: DefectStatus::Open,
    claims: Vec::new(),
    record: None,
});
stored_note!(Risk, RiskId, {
    status: RiskStatus::Open,
    record: None,
});
stored_note!(Note, NoteId, {
    status: NoteStatus::Open,
    record: None,
});
stored_note!(Trap, TrapId, {
    status: TrapStatus::Active,
    record: None,
});
stored_note!(Alert, AlertId, {
    status: AlertStatus::Raised,
    acknowledged: None,
    closed: None,
});
