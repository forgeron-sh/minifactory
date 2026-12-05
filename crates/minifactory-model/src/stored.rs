//! What is stored of an entity: a record per write and the snapshot after it, and the
//! checks every writer runs before writing one. They do no I/O, so the git store and
//! the server call the same ones (DEC-0104).

use crate::alert::{Alert, AlertEvent, AlertStatus};
use crate::architecture::Architecture;
use crate::debt::{Debt, DebtEvent, DebtStatus};
use crate::defect::{Defect, DefectEvent, DefectStatus};
use crate::plain_note::{Note, NoteEvent, NoteStatus};
use crate::product::Product;
use crate::research::Research;
use crate::risk::{Risk, RiskEvent, RiskStatus};
use crate::trap::{Trap, TrapEvent, TrapStatus};
use crate::{
    AlertId, ArchitectureId, DebtId, DefectId, Delivery, DeliveryEvent, DeliveryId, DeliveryStatus,
    NoteId, ProductId, ResearchId, RiskId, StrategicEvent, StrategicInitiative,
    StrategicInitiativeId, StrategicStatus, Ticket, TicketEvent, TicketId, TrapId,
};
use crate::{
    Change, Decision, DecisionEvent, DecisionId, Drive, DriveEvent, DriveId, FixId, FixItem,
    FixSnapshot, Initiative, InitiativeEvent, InitiativeId, InitiativeStatus, Milestone,
    MilestoneId, MilestoneSnapshot, Mission, MissionEvent, MissionId, MissionSnapshot, NumberedId,
    Question, QuestionEvent, QuestionId, Role, Session, SessionId, Snapshot,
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
/// Only the model's seventeen types implement it. A writer trusts `written_alone`, `create`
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
    impl Sealed for crate::Delivery {}
    impl Sealed for crate::StrategicInitiative {}
    impl Sealed for crate::Ticket {}
    impl Sealed for crate::product::Product {}
    impl Sealed for crate::research::Research {}
    impl Sealed for crate::bench::Bench {}
    impl Sealed for crate::architecture::Architecture {}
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

    /// The human's gates on a mission (DEC-0010): the model's `apply` has no actor, so
    /// they are held here, for every writer and every path, a group's included.
    fn refused_for(record: &RecordOf<Self>, actor: Role) -> Option<&'static str> {
        let gate = match record {
            Record::Created(_) => false,
            Record::Event(event) => match event {
                MissionEvent::Validated { .. }
                | MissionEvent::Resolved { .. }
                | MissionEvent::Held { .. }
                | MissionEvent::Released { .. }
                | MissionEvent::HumanApproved { .. }
                | MissionEvent::Contradicted { .. }
                | MissionEvent::Abandoned { .. } => true,
                MissionEvent::Started { .. }
                | MissionEvent::ReviewRequested { .. }
                | MissionEvent::ChangeOpened { .. }
                | MissionEvent::ChecksRecorded { .. }
                | MissionEvent::ChecksPassed { .. }
                | MissionEvent::ChecksFailed { .. }
                | MissionEvent::Merged { .. }
                | MissionEvent::HumanRequested { .. }
                | MissionEvent::Verdict { .. }
                | MissionEvent::Conflicted { .. } => false,
            },
        };
        (gate && !actor.is_human()).then_some(
            "a mission is validated, resolved, held, released, abandoned or sent back by a contradiction by the human alone (DEC-0010)",
        )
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
        Decision {
            authorizes: definition.authorizes,
            template: definition.template,
            delta: definition.delta,
            architecture_delta: definition.architecture_delta,
            ..Decision::new(definition.id, definition.title).with_body(definition.body)
        }
    }

    /// A decision belongs to no board.
    fn written_alone(record: &RecordOf<Self>) -> bool {
        match record {
            Record::Created(_) | Record::Event(_) => true,
        }
    }

    /// Only the server, accepting a decision whose delta went stale, returns it to draft.
    fn refused_by_append(record: &RecordOf<Self>) -> Option<&'static str> {
        match record {
            Record::Event(DecisionEvent::Returned { .. }) => Some(
                "a decision returns to draft when its acceptance finds a stale delta, not by a command",
            ),
            Record::Created(_) | Record::Event(_) => None,
        }
    }

    /// Accepting, rejecting and superseding are the human's (DEC-0010).
    fn refused_for(record: &RecordOf<Self>, actor: Role) -> Option<&'static str> {
        let gate = match record {
            Record::Created(_) => false,
            Record::Event(
                DecisionEvent::Accepted { .. }
                | DecisionEvent::Rejected { .. }
                | DecisionEvent::Superseded { .. },
            ) => true,
            // A draft is rewritten by whoever proposed it; the server returns it to draft.
            Record::Event(DecisionEvent::Redrafted { .. } | DecisionEvent::Returned { .. }) => {
                false
            }
        };
        (gate && !actor.is_human()).then_some(
            "a decision is accepted, rejected or superseded by the human alone (DEC-0010)",
        )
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

impl Stored for Delivery {
    type Id = DeliveryId;
    type Definition = Delivery;

    fn id(&self) -> DeliveryId {
        self.id
    }

    fn definition_id(definition: &Delivery) -> DeliveryId {
        definition.id
    }

    fn numbered(definition: Delivery, id: DeliveryId) -> Delivery {
        Delivery { id, ..definition }
    }

    /// A delivery is created draft with no plan whatever its definition says: only an
    /// event, which a human alone sends, moves it.
    fn create(definition: Delivery) -> Self {
        Delivery {
            status: DeliveryStatus::Draft,
            plan: None,
            ..definition
        }
    }

    /// A delivery belongs to no board.
    fn written_alone(record: &RecordOf<Self>) -> bool {
        match record {
            Record::Created(_) | Record::Event(_) => true,
        }
    }

    /// Every move of a delivery is the human's (DEC-0010); creating a draft is open to
    /// every role, the steward included.
    fn refused_for(record: &RecordOf<Self>, actor: Role) -> Option<&'static str> {
        let gate = match record {
            Record::Created(_) => false,
            Record::Event(
                DeliveryEvent::Planned { .. }
                | DeliveryEvent::Activated { .. }
                | DeliveryEvent::ReviewRequested { .. }
                | DeliveryEvent::Done { .. }
                | DeliveryEvent::Abandoned { .. },
            ) => true,
        };
        (gate && !actor.is_human()).then_some(
            "a delivery is moved on by the human alone, once the draft exists (DEC-0010)",
        )
    }
}

impl Stored for StrategicInitiative {
    type Id = StrategicInitiativeId;
    type Definition = StrategicInitiative;

    fn id(&self) -> StrategicInitiativeId {
        self.id
    }

    fn definition_id(definition: &StrategicInitiative) -> StrategicInitiativeId {
        definition.id
    }

    fn numbered(definition: StrategicInitiative, id: StrategicInitiativeId) -> StrategicInitiative {
        StrategicInitiative { id, ..definition }
    }

    /// Created draft, with no reading and no plan, whatever its definition says.
    fn create(definition: StrategicInitiative) -> Self {
        StrategicInitiative {
            status: StrategicStatus::Draft,
            history: Vec::new(),
            plan: None,
            ..definition
        }
    }

    /// A strategic initiative belongs to no board.
    fn written_alone(record: &RecordOf<Self>) -> bool {
        match record {
            Record::Created(_) | Record::Event(_) => true,
        }
    }

    /// Every move is the human's (DEC-0010); only a reading of the measure is open to an
    /// agent.
    fn refused_for(record: &RecordOf<Self>, actor: Role) -> Option<&'static str> {
        // The steward proposes draft deliveries and no initiative (DEC-0063).
        if matches!(record, Record::Created(_)) && actor == Role::Steward {
            return Some(
                "the steward proposes deliveries, never a strategic initiative (DEC-0063)",
            );
        }
        let gate = match record {
            Record::Created(_) | Record::Event(StrategicEvent::Measured { .. }) => false,
            Record::Event(
                StrategicEvent::Planned { .. }
                | StrategicEvent::Retargeted { .. }
                | StrategicEvent::Activated { .. }
                | StrategicEvent::ReviewRequested { .. }
                | StrategicEvent::Achieved { .. }
                | StrategicEvent::Dropped { .. },
            ) => true,
        };
        (gate && !actor.is_human()).then_some(
            "a strategic initiative is moved on by the human alone, once the draft exists (DEC-0010)",
        )
    }
}

impl Stored for Product {
    type Id = ProductId;
    type Definition = Product;

    fn id(&self) -> ProductId {
        self.id
    }

    fn definition_id(definition: &Product) -> ProductId {
        definition.id
    }

    fn numbered(definition: Product, id: ProductId) -> Product {
        Product { id, ..definition }
    }

    /// A Product starts empty whatever its definition says: entries come from deltas.
    fn create(definition: Product) -> Self {
        Product::empty(definition.id)
    }

    /// The Product belongs to no board.
    fn written_alone(record: &RecordOf<Self>) -> bool {
        match record {
            Record::Created(_) | Record::Event(_) => true,
        }
    }

    /// No command writes the Product: the delta of a decision is applied when the decision
    /// is accepted, in the same write (DEC-0068).
    fn refused_by_append(record: &RecordOf<Self>) -> Option<&'static str> {
        match record {
            Record::Created(_) | Record::Event(_) => Some(
                "the Product is written by accepting a decision that carries a delta (DEC-0068)",
            ),
        }
    }
}

impl Stored for Research {
    type Id = ResearchId;
    type Definition = Research;

    fn id(&self) -> ResearchId {
        self.id
    }

    fn definition_id(definition: &Research) -> ResearchId {
        definition.id
    }

    fn numbered(definition: Research, id: ResearchId) -> Research {
        Research { id, ..definition }
    }

    /// A new entry has no history, whatever its definition says: only a recheck writes it.
    fn create(definition: Research) -> Self {
        Research {
            history: Vec::new(),
            ..definition
        }
    }

    /// Research belongs to no board.
    fn written_alone(record: &RecordOf<Self>) -> bool {
        match record {
            Record::Created(_) | Record::Event(_) => true,
        }
    }
}

impl Stored for crate::bench::Bench {
    type Id = crate::BenchId;
    type Definition = crate::bench::Bench;

    fn id(&self) -> crate::BenchId {
        self.id
    }

    fn definition_id(definition: &crate::bench::Bench) -> crate::BenchId {
        definition.id
    }

    fn numbered(definition: crate::bench::Bench, id: crate::BenchId) -> crate::bench::Bench {
        crate::bench::Bench { id, ..definition }
    }

    /// A bench is always asked: what its stages produce comes only from their events.
    fn create(definition: crate::bench::Bench) -> Self {
        crate::bench::Bench {
            constraints: Vec::new(),
            criteria: Vec::new(),
            script: None,
            state: crate::bench::BenchState::Asked,
            options: Vec::new(),
            research: Vec::new(),
            rounds: Vec::new(),
            presented_rounds: 0,
            recommendation: None,
            dropped: None,
            ..definition
        }
    }

    /// A bench belongs to no board.
    fn written_alone(record: &RecordOf<Self>) -> bool {
        match record {
            Record::Created(_) | Record::Event(_) => true,
        }
    }
}

impl Stored for Architecture {
    type Id = ArchitectureId;
    type Definition = Architecture;

    fn id(&self) -> ArchitectureId {
        self.id
    }

    fn definition_id(definition: &Architecture) -> ArchitectureId {
        definition.id
    }

    fn numbered(definition: Architecture, id: ArchitectureId) -> Architecture {
        Architecture { id, ..definition }
    }

    /// A Architecture starts empty whatever its definition says: entries come from deltas.
    fn create(definition: Architecture) -> Self {
        Architecture::empty(definition.id)
    }

    /// The Architecture belongs to no board.
    fn written_alone(record: &RecordOf<Self>) -> bool {
        match record {
            Record::Created(_) | Record::Event(_) => true,
        }
    }

    /// No command writes the Architecture: the delta of a decision is applied when the decision
    /// is accepted, in the same write (DEC-0068).
    fn refused_by_append(record: &RecordOf<Self>) -> Option<&'static str> {
        match record {
            Record::Created(_) | Record::Event(_) => Some(
                "the Architecture is written by accepting a decision that carries a delta (DEC-0068)",
            ),
        }
    }
}

impl Stored for Ticket {
    type Id = TicketId;
    type Definition = Ticket;

    fn id(&self) -> TicketId {
        self.id
    }

    fn definition_id(definition: &Ticket) -> TicketId {
        definition.id
    }

    fn numbered(definition: Ticket, id: TicketId) -> Ticket {
        Ticket { id, ..definition }
    }

    /// A ticket is created in backlog or triage by its source whatever its definition
    /// says, with no mission and no dismissal: only an event moves it.
    fn create(definition: Ticket) -> Self {
        let status = definition.first_status();
        Ticket {
            status,
            dismissal: None,
            followed: None,
            ..definition
        }
    }

    /// A ticket belongs to no board.
    fn written_alone(record: &RecordOf<Self>) -> bool {
        match record {
            Record::Created(_) | Record::Event(_) => true,
        }
    }

    /// Leaving triage and `won't do` are the human's gates (DEC-0065). `planned`, `in
    /// progress` and `done` are refused to every role: the missions that close the ticket
    /// move it, and no one sets them by hand.
    fn refused_for(record: &RecordOf<Self>, actor: Role) -> Option<&'static str> {
        match record {
            Record::Created(_) => None,
            Record::Event(TicketEvent::Followed { .. }) => Some(
                "planned, in progress and done follow the mission that closes the ticket, never set by hand (DEC-0065)",
            ),
            Record::Event(TicketEvent::Accepted { .. } | TicketEvent::WontDo { .. }) => (!actor
                .is_human())
            .then_some("a ticket leaves triage or becomes won't do by the human's gate (DEC-0065)"),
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

    /// A drive's caps are the human's (DEC-0018).
    fn refused_for(record: &RecordOf<Self>, actor: Role) -> Option<&'static str> {
        let gate = match record {
            Record::Created(_) | Record::Event(DriveEvent::Cleaned { .. }) => false,
            Record::Event(DriveEvent::CapsChanged { .. }) => true,
        };
        (gate && !actor.is_human())
            .then_some("a drive's caps are changed by the human alone (DEC-0018)")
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
            declined: None,
            destination: None,
            superseded: None,
            ..definition
        }
    }

    /// A question belongs to no board: it waits on the human, not on a step of the flow.
    fn written_alone(record: &RecordOf<Self>) -> bool {
        match record {
            Record::Created(_) | Record::Event(_) => true,
        }
    }

    /// The answer is the human's (DEC-0017), and a question asked as the human is the
    /// human's to write. The author answers from the record or declines what is routed to
    /// it (DEC-0066). `Assumed` is derived from the delay and written by the policy, from the
    /// server's sweep (DEC-0074), never by a person or an agent; a contradiction is the
    /// human's.
    fn refused_for(record: &RecordOf<Self>, actor: Role) -> Option<&'static str> {
        match record {
            Record::Created(question) if !question.role.is_human() => None,
            Record::Created(_) | Record::Event(QuestionEvent::Answered { .. }) => (!actor
                .is_human())
            .then_some(
                "a question is answered, or asked as the human, by the human alone (DEC-0017)",
            ),
            Record::Event(
                QuestionEvent::AnsweredFromRecord { .. } | QuestionEvent::Declined { .. },
            ) => (actor != Role::Author).then_some(
                "a routed question is answered from the record, or declined, by the author alone (DEC-0066)",
            ),
            Record::Event(QuestionEvent::Assumed { .. }) => (actor != Role::Policy).then_some(
                "a question becomes assumed when its delay passes, written by the policy alone, as the server's sweep (DEC-0066, DEC-0074)",
            ),
            Record::Event(QuestionEvent::Contradicted { .. }) => (!actor.is_human()).then_some(
                "an assumption is contradicted by the human alone (DEC-0066)",
            ),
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

            /// A record that names the human as its author, or as the role of its step,
            /// passes the human's gates of DEC-0046 in the model, so only the human
            /// writes it.
            fn refused_for(record: &RecordOf<Self>, actor: Role) -> Option<&'static str> {
                let human = match record {
                    Record::Created(note) => note.base.author.role.is_human(),
                    Record::Event(event) => event_by(event).is_human(),
                };
                (human && !actor.is_human())
                    .then_some("a note's record that names the human is written by the human alone (DEC-0010)")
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

/// The role a note's event names as the one that took its step.
trait NamedBy {
    fn by(&self) -> Role;
}

fn event_by(event: &impl NamedBy) -> Role {
    event.by()
}

impl NamedBy for DebtEvent {
    fn by(&self) -> Role {
        match self {
            DebtEvent::FixClaimed { by, .. }
            | DebtEvent::Fixed { by, .. }
            | DebtEvent::Obsoleted { by, .. }
            | DebtEvent::MovedToProject { by, .. } => *by,
        }
    }
}

impl NamedBy for DefectEvent {
    fn by(&self) -> Role {
        match self {
            DefectEvent::FixClaimed { by, .. }
            | DefectEvent::Fixed { by, .. }
            | DefectEvent::Obsoleted { by, .. }
            | DefectEvent::MovedToProject { by, .. } => *by,
        }
    }
}

impl NamedBy for RiskEvent {
    fn by(&self) -> Role {
        match self {
            RiskEvent::Mitigated { by, .. }
            | RiskEvent::Accepted { by, .. }
            | RiskEvent::Obsoleted { by, .. }
            | RiskEvent::MovedToProject { by, .. } => *by,
        }
    }
}

impl NamedBy for NoteEvent {
    fn by(&self) -> Role {
        match self {
            NoteEvent::Archived { by, .. } | NoteEvent::MovedToProject { by, .. } => *by,
        }
    }
}

impl NamedBy for TrapEvent {
    fn by(&self) -> Role {
        match self {
            TrapEvent::Obsoleted { by, .. } | TrapEvent::MovedToProject { by, .. } => *by,
        }
    }
}

impl NamedBy for AlertEvent {
    fn by(&self) -> Role {
        match self {
            AlertEvent::Acknowledged { by, .. }
            | AlertEvent::Closed { by, .. }
            | AlertEvent::MovedToProject { by, .. } => *by,
        }
    }
}

/// Why a change of a group is refused to `actor`, by its entity's [`Stored::refused_for`]:
/// a group passes the same gates as a record written alone.
pub fn change_refused_for(change: &Change, actor: Role) -> Option<&'static str> {
    match change {
        Change::Mission(event) => {
            MissionSnapshot::refused_for(&Record::Event(event.clone()), actor)
        }
        Change::Milestone(event) => {
            MilestoneSnapshot::refused_for(&Record::Event(event.clone()), actor)
        }
        Change::Fix(event) => FixSnapshot::refused_for(&Record::Event(event.clone()), actor),
        Change::NewFix(item) => FixSnapshot::refused_for(&Record::Created(item.clone()), actor),
    }
}
