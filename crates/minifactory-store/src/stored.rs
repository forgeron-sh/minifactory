//! What an entity's ref holds: a record per commit and the snapshot after it.

use minifactory_model::alert::{Alert, AlertStatus};
use minifactory_model::debt::{Debt, DebtStatus};
use minifactory_model::defect::{Defect, DefectStatus};
use minifactory_model::plain_note::{Note, NoteStatus};
use minifactory_model::risk::{Risk, RiskStatus};
use minifactory_model::trap::{Trap, TrapStatus};
use minifactory_model::{AlertId, DebtId, DefectId, NoteId, RiskId, TrapId};
use minifactory_model::{
    Decision, DecisionId, Drive, DriveEvent, DriveId, FixId, FixItem, FixSnapshot, Initiative,
    InitiativeId, InitiativeStatus, Milestone, MilestoneId, MilestoneSnapshot, Mission, MissionId,
    MissionSnapshot, NumberedId, Question, QuestionId, Session, SessionId, Snapshot,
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
///
/// Only the store's thirteen types implement it. `append` trusts `written_alone`, `create`
/// and the snapshot's `apply` to keep a board's records off the per-entity path, so a
/// caller's own type would let it write what `Board::apply` refuses:
///
/// ```compile_fail,E0277
/// use minifactory_model::{
///     Milestone, MilestoneId, MilestoneSnapshot, Refusal, Snapshot, SnapshotIssue,
/// };
/// use minifactory_store::{RecordOf, Stored};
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
///     fn create(definition: Milestone) -> Self {
///         Bypass(MilestoneSnapshot::new(definition))
///     }
///     fn written_alone(_: &RecordOf<Self>) -> bool {
///         true
///     }
/// }
/// ```
///
/// The store's own types still go through `append`, `read`, `history` and `replay`:
///
/// ```no_run
/// use minifactory_model::{MilestoneId, MilestoneSnapshot, Role};
/// use minifactory_store::{Head, RecordOf, Store, StoreError};
///
/// fn step(
///     store: &Store,
///     id: MilestoneId,
///     head: Head,
///     record: &RecordOf<MilestoneSnapshot>,
/// ) -> Result<Head, StoreError> {
///     store.append::<MilestoneSnapshot>(id, Some(head), record, Role::Coder)
/// }
///
/// fn latest(store: &Store, id: MilestoneId) -> Result<bool, StoreError> {
///     let read = store.read::<MilestoneSnapshot>(id)?;
///     let replayed = store.replay::<MilestoneSnapshot>(id)?;
///     let history = store.history::<MilestoneSnapshot>(id)?;
///     Ok(read.is_some() == replayed.is_some() && !history.is_empty())
/// }
/// ```
pub trait Stored:
    sealed::Sealed + Snapshot<Event: Serialize + DeserializeOwned> + Serialize + DeserializeOwned
{
    type Id: NumberedId;
    type Definition: Clone + Serialize + DeserializeOwned;

    fn id(&self) -> Self::Id;

    fn definition_id(definition: &Self::Definition) -> Self::Id;

    /// The snapshot right after creation, before any event.
    fn create(definition: Self::Definition) -> Self;

    /// Whether `append` may write the record on its own. A record that changes what a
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
}

/// Public in a private module: callers can name `Stored` but cannot implement it.
mod sealed {
    pub trait Sealed {}

    impl Sealed for minifactory_model::MissionSnapshot {}
    impl Sealed for minifactory_model::MilestoneSnapshot {}
    impl Sealed for minifactory_model::FixSnapshot {}
    impl Sealed for minifactory_model::Decision {}
    impl Sealed for minifactory_model::Drive {}
    impl Sealed for minifactory_model::Session {}
    impl Sealed for minifactory_model::Question {}
    impl Sealed for minifactory_model::debt::Debt {}
    impl Sealed for minifactory_model::defect::Defect {}
    impl Sealed for minifactory_model::risk::Risk {}
    impl Sealed for minifactory_model::plain_note::Note {}
    impl Sealed for minifactory_model::trap::Trap {}
    impl Sealed for minifactory_model::alert::Alert {}
    impl Sealed for minifactory_model::Initiative {}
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

impl Stored for Debt {
    type Id = DebtId;
    type Definition = Debt;

    fn id(&self) -> DebtId {
        self.id
    }

    fn definition_id(definition: &Debt) -> DebtId {
        definition.id
    }

    /// A note is created in its first status, with no claim and no status record,
    /// whatever its definition says: only an event moves it, by a role the model allows
    /// (DEC-0046).
    fn create(definition: Debt) -> Self {
        Debt {
            status: DebtStatus::Open,
            claims: Vec::new(),
            record: None,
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

impl Stored for Defect {
    type Id = DefectId;
    type Definition = Defect;

    fn id(&self) -> DefectId {
        self.id
    }

    fn definition_id(definition: &Defect) -> DefectId {
        definition.id
    }

    /// A note is created in its first status, with no claim and no status record,
    /// whatever its definition says: only an event moves it, by a role the model allows
    /// (DEC-0046).
    fn create(definition: Defect) -> Self {
        Defect {
            status: DefectStatus::Open,
            claims: Vec::new(),
            record: None,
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

impl Stored for Risk {
    type Id = RiskId;
    type Definition = Risk;

    fn id(&self) -> RiskId {
        self.id
    }

    fn definition_id(definition: &Risk) -> RiskId {
        definition.id
    }

    /// A note is created in its first status, with no claim and no status record,
    /// whatever its definition says: only an event moves it, by a role the model allows
    /// (DEC-0046).
    fn create(definition: Risk) -> Self {
        Risk {
            status: RiskStatus::Open,
            record: None,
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

impl Stored for Note {
    type Id = NoteId;
    type Definition = Note;

    fn id(&self) -> NoteId {
        self.id
    }

    fn definition_id(definition: &Note) -> NoteId {
        definition.id
    }

    /// A note is created in its first status, with no claim and no status record,
    /// whatever its definition says: only an event moves it, by a role the model allows
    /// (DEC-0046).
    fn create(definition: Note) -> Self {
        Note {
            status: NoteStatus::Open,
            record: None,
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

impl Stored for Trap {
    type Id = TrapId;
    type Definition = Trap;

    fn id(&self) -> TrapId {
        self.id
    }

    fn definition_id(definition: &Trap) -> TrapId {
        definition.id
    }

    /// A note is created in its first status, with no claim and no status record,
    /// whatever its definition says: only an event moves it, by a role the model allows
    /// (DEC-0046).
    fn create(definition: Trap) -> Self {
        Trap {
            status: TrapStatus::Active,
            record: None,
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

impl Stored for Alert {
    type Id = AlertId;
    type Definition = Alert;

    fn id(&self) -> AlertId {
        self.id
    }

    fn definition_id(definition: &Alert) -> AlertId {
        definition.id
    }

    /// A note is created in its first status, with no claim and no status record,
    /// whatever its definition says: only an event moves it, by a role the model allows
    /// (DEC-0046).
    fn create(definition: Alert) -> Self {
        Alert {
            status: AlertStatus::Raised,
            acknowledged: None,
            closed: None,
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
