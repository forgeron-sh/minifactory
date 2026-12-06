//! Fixtures shared by the server's tests: one entity of each kind the model stores, as
//! the store's own tests write them, and a valid and a refused event for each.

use std::num::NonZeroU32;

use minifactory_model::note::{Effort, NoteAuthor, NoteLink, NoteScope, Priority, SessionPlace};
use minifactory_model::trap::{Trap, TrapEvent};
use minifactory_model::{
    Decision, DecisionEvent, DecisionId, Delivery, DeliveryEvent, DeliveryId, Drive, DriveEvent,
    DriveId, EntityId, FixId, FixItem, HumanForm, Layout, Milestone, MilestoneEvent, MilestoneId,
    Mission, MissionEvent, MissionId, Origin, Question, QuestionEvent, QuestionId, Role, Scope,
    Session, SessionEvent, SessionId, Source, Ticket, TicketEvent, TicketId, TicketType, Timestamp,
    TrapId,
};
use minifactory_protocol::{Definition, Event};

pub const HUMAN: Role = Role::Human(HumanForm::Terminal);

const WRITTEN: u64 = 1_000_000;

pub fn t(offset: u64) -> Timestamp {
    Timestamp::from_unix_seconds(WRITTEN + offset)
}

pub fn mis(n: u32) -> MissionId {
    MissionId::new(n)
}

pub fn mil(n: u32) -> MilestoneId {
    MilestoneId::new(n)
}

pub fn mission(n: u32, milestones: &[u32]) -> Mission {
    let mut mission = Mission::new(mis(n), "Server");
    mission.milestones = milestones.iter().copied().map(mil).collect();
    mission
}

pub fn milestone(n: u32, of: u32) -> Milestone {
    Milestone::new(
        mil(n),
        mis(of),
        NonZeroU32::new(n).unwrap(),
        format!("milestone {n}"),
    )
}

pub fn fix_item(n: u32, round: u8) -> FixItem {
    FixItem::new(FixId::new(n), mis(1), round, format!("finding {n}"))
}

pub fn decision(n: u32) -> Decision {
    Decision::new(DecisionId::new(n), "One writer per project")
}

pub fn drive(n: u32) -> Drive {
    Drive::new(DriveId::new(n), "references", Scope::Project, Layout::Free)
}

pub fn notebook(n: u32) -> Drive {
    Drive::new(DriveId::new(n), "notebook", Scope::Project, Layout::Free)
}

pub fn session(n: u32) -> Session {
    Session::start(SessionId::new(n), mis(1), Role::Coder, "laptop", t(0), 300).unwrap()
}

pub fn question(n: u32) -> Question {
    Question::ask(
        QuestionId::new(n),
        mis(1),
        SessionId::new(2),
        Role::Coder,
        "Keep the old flag?",
        vec!["yes".to_owned(), "no".to_owned()],
        t(0),
    )
    .unwrap()
}

pub fn delivery(n: u32) -> Delivery {
    Delivery::new(
        DeliveryId::new(n),
        "Typed notes",
        "Notes keep their kind.",
        Origin::Human,
        None,
    )
    .unwrap()
}

fn author() -> NoteAuthor {
    NoteAuthor {
        role: Role::Reviewer,
        session: Some(SessionId::new(1)),
    }
}

fn place() -> Option<SessionPlace> {
    Some(SessionPlace {
        mission: mis(1),
        delivery: None,
    })
}

fn links() -> Vec<NoteLink> {
    vec![NoteLink::Entity(EntityId::Mission(mis(1)))]
}

fn scope() -> NoteScope {
    NoteScope::Mission(mis(1))
}

/// A debt ticket written by the reviewer's session, so it waits in triage.
pub fn ticket(n: u32) -> Ticket {
    Ticket::write(
        TicketId::new(TicketType::Debt, n),
        "Rename the helper",
        "",
        scope(),
        author(),
        place(),
        links(),
        Priority::Medium,
        Source::Agent {
            role: Role::Reviewer,
            session: SessionId::new(1),
        },
        minifactory_model::Properties::Debt { effort: Effort::S },
        t(0),
    )
    .unwrap()
}

pub fn trap(n: u32) -> Trap {
    Trap::write(
        TrapId::new(n),
        "Careful with the lock",
        "",
        scope(),
        author(),
        place(),
        links(),
        t(0),
    )
    .unwrap()
}

/// One entity of a kind, created at number 1, with events to append in order, each
/// with its actor. Each case holds at least one event the model accepts and one it
/// refuses, or a creation that is refused.
pub struct Case {
    pub name: &'static str,
    pub definition: Definition,
    pub events: Vec<(Event, Role)>,
}

/// One case per kind the model stores.
pub fn cases() -> Vec<Case> {
    let human = HUMAN;
    vec![
        Case {
            name: "mission",
            definition: Definition::Mission(mission(1, &[1])),
            // Every event of a mission is part of its board.
            events: vec![(
                Event::Mission(MissionEvent::Validated { mission: mis(1) }),
                human,
            )],
        },
        Case {
            name: "milestone",
            definition: Definition::Milestone(milestone(1, 1)),
            events: vec![(
                Event::Milestone(MilestoneEvent::Started { milestone: mil(1) }),
                Role::Coder,
            )],
        },
        Case {
            name: "fix item",
            // A fix item comes with the verdict that opens its round.
            definition: Definition::Fix(fix_item(1, 1)),
            events: Vec::new(),
        },
        Case {
            name: "decision",
            definition: Definition::Decision(decision(1)),
            events: vec![
                // The human's gate, declared by an agent role.
                (
                    Event::Decision(DecisionEvent::Accepted {
                        decision: DecisionId::new(1),
                    }),
                    Role::Coder,
                ),
                (
                    Event::Decision(DecisionEvent::Accepted {
                        decision: DecisionId::new(1),
                    }),
                    human,
                ),
                (
                    Event::Decision(DecisionEvent::Rejected {
                        decision: DecisionId::new(1),
                    }),
                    human,
                ),
            ],
        },
        Case {
            name: "drive",
            definition: Definition::Drive(drive(1)),
            events: vec![
                (
                    Event::Drive(DriveEvent::CapsChanged {
                        bytes: 2048,
                        files: 4,
                    }),
                    human,
                ),
                (
                    Event::Drive(DriveEvent::CapsChanged { bytes: 0, files: 4 }),
                    human,
                ),
            ],
        },
        Case {
            name: "session",
            definition: Definition::Session(session(1)),
            events: vec![
                (
                    Event::Session(SessionEvent::Heartbeat { at: t(10) }),
                    Role::Coder,
                ),
                (
                    Event::Session(SessionEvent::Lost { at: t(20) }),
                    Role::Coder,
                ),
            ],
        },
        Case {
            name: "pitch",
            definition: Definition::Pitch(
                minifactory_model::Pitch::new(
                    minifactory_model::PitchId::new(1),
                    "Offline notes",
                    "Notes are lost offline.",
                    Vec::new(),
                    Vec::new(),
                    None,
                )
                .unwrap(),
            ),
            events: vec![
                (
                    Event::Pitch(minifactory_model::PitchEvent::Explored {
                        pitch: minifactory_model::PitchId::new(1),
                    }),
                    human,
                ),
                // A bet follows the acceptance of its decision, never a command.
                (
                    Event::Pitch(minifactory_model::PitchEvent::Bet {
                        pitch: minifactory_model::PitchId::new(1),
                        decision: DecisionId::new(1),
                        delivery: minifactory_model::DeliveryId::new(1),
                    }),
                    human,
                ),
            ],
        },
        Case {
            name: "question",
            definition: Definition::Question(question(1)),
            events: vec![
                (
                    Event::Question(QuestionEvent::Answered {
                        at: t(1),
                        text: " ".to_owned(),
                        destination: minifactory_model::Destination::Local,
                    }),
                    human,
                ),
                (
                    Event::Question(QuestionEvent::Answered {
                        at: t(1),
                        text: "yes".to_owned(),
                        destination: minifactory_model::Destination::Local,
                    }),
                    human,
                ),
            ],
        },
        Case {
            name: "ticket",
            definition: Definition::Ticket(ticket(1)),
            events: vec![
                (
                    Event::Ticket(TicketEvent::Accepted {
                        by: Role::Reviewer,
                        at: t(1),
                    }),
                    Role::Reviewer,
                ),
                (
                    Event::Ticket(TicketEvent::Accepted {
                        by: human,
                        at: t(1),
                    }),
                    human,
                ),
            ],
        },
        Case {
            name: "trap",
            definition: Definition::Trap(trap(1)),
            events: vec![
                (
                    Event::Trap(TrapEvent::Obsoleted {
                        by: Role::Coder,
                        at: t(1),
                        reason: "gone".to_owned(),
                    }),
                    Role::Coder,
                ),
                (
                    Event::Trap(TrapEvent::Obsoleted {
                        by: Role::Reviewer,
                        at: t(1),
                        reason: "gone".to_owned(),
                    }),
                    Role::Reviewer,
                ),
            ],
        },
        Case {
            name: "delivery",
            definition: Definition::Delivery(delivery(1)),
            events: vec![
                (
                    Event::Delivery(DeliveryEvent::Activated {
                        delivery: DeliveryId::new(1),
                    }),
                    Role::Coder,
                ),
                (
                    Event::Delivery(DeliveryEvent::Activated {
                        delivery: DeliveryId::new(1),
                    }),
                    human,
                ),
            ],
        },
    ]
}
