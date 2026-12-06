//! MIS-0184: a ticket follows the missions that close it, and the steward leaves triage
//! only when the policy of the gate lets it. A mission names the tickets it closes; the
//! server moves each one in the write that moves the mission, as the policy and never by
//! hand (DEC-0065), and closes the GitHub issue of a ticket that is done.

use std::collections::BTreeSet;
use std::num::NonZeroU32;
use std::sync::{Arc, Mutex};

use minifactory_model::note::{Actor, Effort, Evidence, NoteAuthor, NoteScope, Priority, Severity};
use minifactory_model::{
    Board, Declaration, EntityId, Gate, HumanForm, Milestone, MilestoneEvent, MilestoneId,
    MissionId, Policy, Properties, Role, SessionId, Setting, Source, Ticket, TicketEvent, TicketId,
    TicketStatus, TicketType, Timestamp,
};
use minifactory_protocol::{
    ChangeSettings, Command, Definition, Entity, Event, GroupWrite, Recorded, Refusal, TokenKind,
    Version,
};
use minifactory_server::code::{CodeBackend, CodeError};
use minifactory_server::{Caller, Done, Project, Work};

use crate::common::*;
use crate::writer::{append, create, human, opened};

const HUMAN: Role = Role::Human(HumanForm::Terminal);

fn bug(by_human: bool, source: Source) -> Definition {
    let author = if by_human {
        NoteAuthor {
            role: HUMAN,
            session: None,
        }
    } else {
        NoteAuthor {
            role: Role::Reviewer,
            session: Some(SessionId::new(3)),
        }
    };
    Definition::Ticket(
        Ticket::write(
            TicketId::new(TicketType::Bug, 1),
            "A defect",
            "",
            NoteScope::Project,
            author,
            None,
            vec![],
            Priority::High,
            source,
            Properties::Bug {
                severity: Severity::High,
                effort: Effort::S,
                evidence: Evidence::Reproduced,
                actor: Actor::NormalUse,
            },
            Timestamp::from_unix_seconds(10),
        )
        .unwrap(),
    )
}

fn backlog() -> Definition {
    bug(true, Source::Human)
}

fn def(n: u32) -> TicketId {
    TicketId::new(TicketType::Bug, n)
}

async fn status(project: &Project, ticket: TicketId) -> TicketStatus {
    match project.entity(EntityId::Ticket(ticket)).await.unwrap() {
        Some(versioned) => match versioned.entity {
            Entity::Ticket(ticket) => ticket.status,
            other => panic!("{other:?}"),
        },
        None => panic!("{ticket} does not exist"),
    }
}

/// A mission of the test, driven through the board as the flow writes it.
struct Driven {
    id: MissionId,
    milestone: MilestoneId,
    board: Board,
}

fn one_milestone(n: u32) -> Milestone {
    Milestone::new(
        MilestoneId::new(n),
        MissionId::new(n),
        NonZeroU32::MIN,
        "one",
    )
}

/// Creates mission `n` with its one milestone, closing `tickets`.
async fn closing(project: &Project, n: u32, tickets: &[TicketId]) -> Result<Driven, Refusal> {
    let mut definition = mission(n, &[n]);
    definition.closes = tickets.to_vec();
    create(project, Definition::Mission(definition.clone())).await?;
    create(project, Definition::Milestone(one_milestone(n)))
        .await
        .unwrap();
    let board = Board::new(definition, vec![one_milestone(n)]).unwrap();
    Ok(Driven {
        id: MissionId::new(n),
        milestone: MilestoneId::new(n),
        board,
    })
}

impl Driven {
    async fn step(&mut self, project: &Project, declaration: Declaration) {
        let (group, next) = self.board.declare(&declaration).unwrap();
        let mut read = Vec::new();
        for entity in group.entities() {
            let sequence = project
                .entity(entity)
                .await
                .unwrap()
                .map_or(0, |versioned| versioned.sequence);
            read.push(Version {
                id: entity,
                sequence,
            });
        }
        let work = Work::Command(Command::Group(GroupWrite {
            actor: HUMAN,
            mission: self.id,
            changes: group,
            read,
        }));
        project.write(human(), work).await.unwrap();
        self.board = next;
    }

    async fn start(&mut self, project: &Project) {
        self.step(project, Declaration::Validate).await;
        let milestone = self.milestone;
        self.step(
            project,
            Declaration::Milestone(MilestoneEvent::Started { milestone }),
        )
        .await;
    }

    async fn finish(&mut self, project: &Project) {
        self.start(project).await;
        let milestone = self.milestone;
        let hash = |text: &str| text.parse().unwrap();
        for declaration in [
            Declaration::Milestone(MilestoneEvent::TestsWritten {
                milestone,
                tests: hash("aa"),
            }),
            Declaration::Milestone(MilestoneEvent::ImplementationDone {
                milestone,
                tree: hash("bb"),
            }),
            Declaration::Milestone(MilestoneEvent::Done {
                milestone,
                at: t(10),
            }),
            Declaration::Valid,
        ] {
            self.step(project, declaration).await;
        }
    }
}

#[tokio::test]
async fn a_ticket_follows_the_mission_that_closes_it_and_goes_back_when_it_is_abandoned() {
    let opened = opened();
    create(&opened.project, backlog()).await.unwrap();
    assert_eq!(status(&opened.project, def(1)).await, TicketStatus::Backlog);

    let mut driven = closing(&opened.project, 1, &[def(1)]).await.unwrap();
    assert_eq!(status(&opened.project, def(1)).await, TicketStatus::Planned);
    driven.step(&opened.project, Declaration::Validate).await;
    assert_eq!(status(&opened.project, def(1)).await, TicketStatus::Planned);
    let milestone = driven.milestone;
    driven
        .step(
            &opened.project,
            Declaration::Milestone(MilestoneEvent::Started { milestone }),
        )
        .await;
    assert_eq!(
        status(&opened.project, def(1)).await,
        TicketStatus::InProgress
    );
    driven.step(&opened.project, Declaration::Abandon).await;
    assert_eq!(status(&opened.project, def(1)).await, TicketStatus::Backlog);
}

#[tokio::test]
async fn a_ticket_is_done_when_the_mission_that_closes_it_is() {
    let opened = opened();
    create(&opened.project, backlog()).await.unwrap();
    let mut driven = closing(&opened.project, 1, &[def(1)]).await.unwrap();
    driven.finish(&opened.project).await;
    assert_eq!(status(&opened.project, def(1)).await, TicketStatus::Done);
}

#[tokio::test]
async fn two_missions_close_one_ticket_and_the_abandoned_one_does_not_undo_the_merged_one() {
    let opened = opened();
    create(&opened.project, backlog()).await.unwrap();
    let mut first = closing(&opened.project, 1, &[def(1)]).await.unwrap();
    let mut second = closing(&opened.project, 2, &[def(1)]).await.unwrap();
    assert_eq!(status(&opened.project, def(1)).await, TicketStatus::Planned);
    first.step(&opened.project, Declaration::Abandon).await;
    assert_eq!(status(&opened.project, def(1)).await, TicketStatus::Planned);
    second.finish(&opened.project).await;
    assert_eq!(status(&opened.project, def(1)).await, TicketStatus::Done);
}

#[tokio::test]
async fn a_mission_cannot_close_a_ticket_that_is_missing_done_or_wont_do() {
    let opened = opened();
    let refusal = closing(&opened.project, 1, &[def(1)]).await.err().unwrap();
    assert!(refusal.to_string().contains("DEF-0001"), "{refusal}");
    create(&opened.project, backlog()).await.unwrap();
    let mut driven = closing(&opened.project, 1, &[def(1)]).await.unwrap();
    driven.finish(&opened.project).await;
    let refusal = closing(&opened.project, 2, &[def(1)]).await.err().unwrap();
    assert!(refusal.to_string().contains("done"), "{refusal}");

    create(
        &opened.project,
        Definition::Ticket(
            Ticket::write(
                TicketId::new(TicketType::Bug, 2),
                "Another",
                "",
                NoteScope::Project,
                NoteAuthor {
                    role: HUMAN,
                    session: None,
                },
                None,
                vec![],
                Priority::Low,
                Source::Human,
                Properties::Bug {
                    severity: Severity::Low,
                    effort: Effort::S,
                    evidence: Evidence::Reproduced,
                    actor: Actor::NormalUse,
                },
                Timestamp::from_unix_seconds(10),
            )
            .unwrap(),
        ),
    )
    .await
    .unwrap();
    let sequence = opened
        .project
        .entity(EntityId::Ticket(def(2)))
        .await
        .unwrap()
        .unwrap()
        .sequence;
    append(
        &opened.project,
        EntityId::Ticket(def(2)),
        sequence,
        Event::Ticket(TicketEvent::WontDo {
            by: HUMAN,
            at: Timestamp::from_unix_seconds(20),
            reason: "duplicate".to_owned(),
        }),
    )
    .await
    .unwrap();
    let refusal = closing(&opened.project, 2, &[def(2)]).await.err().unwrap();
    assert!(refusal.to_string().contains("won't do"), "{refusal}");
}

#[tokio::test]
async fn a_ticket_in_triage_follows_its_mission_once_accepted() {
    let opened = opened();
    create(
        &opened.project,
        bug(
            false,
            Source::Agent {
                role: Role::Reviewer,
                session: SessionId::new(3),
            },
        ),
    )
    .await
    .unwrap();
    assert_eq!(status(&opened.project, def(1)).await, TicketStatus::Triage);
    closing(&opened.project, 1, &[def(1)]).await.unwrap();
    assert_eq!(status(&opened.project, def(1)).await, TicketStatus::Triage);
    let sequence = opened
        .project
        .entity(EntityId::Ticket(def(1)))
        .await
        .unwrap()
        .unwrap()
        .sequence;
    let written = append(
        &opened.project,
        EntityId::Ticket(def(1)),
        sequence,
        Event::Ticket(TicketEvent::Accepted {
            by: HUMAN,
            at: Timestamp::from_unix_seconds(20),
        }),
    )
    .await
    .unwrap();
    // The answer carries the ticket after the mission moved it, for the sync to send.
    let last = written.entities.last().unwrap();
    assert!(
        matches!(&last.entity, Entity::Ticket(ticket) if ticket.status == TicketStatus::Planned)
    );
    assert_eq!(status(&opened.project, def(1)).await, TicketStatus::Planned);
}

#[tokio::test]
async fn the_follow_is_written_as_the_policy_and_no_role_writes_it_by_hand() {
    let opened = opened();
    create(&opened.project, backlog()).await.unwrap();
    closing(&opened.project, 1, &[def(1)]).await.unwrap();
    let history = opened
        .project
        .history(EntityId::Ticket(def(1)))
        .await
        .unwrap();
    let last = history.last().unwrap();
    assert_eq!(last.actor, Role::Policy);
    assert!(matches!(
        &last.record,
        Recorded::Event(Event::Ticket(TicketEvent::Followed {
            to: TicketStatus::Planned,
            ..
        }))
    ));
}

async fn set_policy(project: &Project, policy: Policy) {
    let work = Work::Command(Command::ChangeSettings(ChangeSettings {
        actor: HUMAN,
        setting: Setting::Gate(Gate::TriageTicket, policy),
    }));
    project.write(human(), work).await.unwrap();
}

fn steward() -> Caller {
    Caller::new("tok-steward", TokenKind::Runner)
}

async fn steward_accepts(project: &Project) -> Result<(), Refusal> {
    let sequence = project
        .entity(EntityId::Ticket(def(1)))
        .await
        .unwrap()
        .unwrap()
        .sequence;
    let work = Work::Command(Command::Append(minifactory_protocol::Append {
        actor: Role::Steward,
        id: EntityId::Ticket(def(1)),
        sequence,
        event: Event::Ticket(TicketEvent::Accepted {
            by: Role::Steward,
            at: Timestamp::from_unix_seconds(20),
        }),
    }));
    match project.write(steward(), work).await? {
        Done::Written(_) => Ok(()),
        other => panic!("{other:?}"),
    }
}

#[tokio::test]
async fn the_steward_accepts_a_ticket_under_auto_and_is_refused_under_human() {
    let opened = opened();
    create(
        &opened.project,
        bug(
            false,
            Source::Agent {
                role: Role::Reviewer,
                session: SessionId::new(3),
            },
        ),
    )
    .await
    .unwrap();

    let refusal = steward_accepts(&opened.project).await.unwrap_err();
    assert!(refusal.to_string().contains("triage-ticket"), "{refusal}");
    assert_eq!(status(&opened.project, def(1)).await, TicketStatus::Triage);

    set_policy(&opened.project, Policy::Auto).await;
    steward_accepts(&opened.project).await.unwrap();
    assert_eq!(status(&opened.project, def(1)).await, TicketStatus::Backlog);
}

#[tokio::test]
async fn the_steward_waits_for_a_veto_delay_and_a_coder_is_refused_under_auto() {
    let opened = opened();
    create(
        &opened.project,
        bug(
            false,
            Source::Agent {
                role: Role::Reviewer,
                session: SessionId::new(3),
            },
        ),
    )
    .await
    .unwrap();
    // Written at second 10 of 1970: any delay has long gone by.
    set_policy(&opened.project, Policy::Veto { delay: 86_400 }).await;
    steward_accepts(&opened.project).await.unwrap();

    let other = opened_with_fresh_ticket().await;
    set_policy(&other.project, Policy::Auto).await;
    let sequence = other
        .project
        .entity(EntityId::Ticket(def(1)))
        .await
        .unwrap()
        .unwrap()
        .sequence;
    let work = Work::Command(Command::Append(minifactory_protocol::Append {
        actor: Role::Coder,
        id: EntityId::Ticket(def(1)),
        sequence,
        event: Event::Ticket(TicketEvent::Accepted {
            by: Role::Coder,
            at: Timestamp::from_unix_seconds(20),
        }),
    }));
    let refusal = other.project.write(steward(), work).await.unwrap_err();
    assert!(refusal.to_string().contains("gate"), "{refusal}");
}

async fn opened_with_fresh_ticket() -> crate::writer::Opened {
    let opened = opened();
    create(
        &opened.project,
        bug(
            false,
            Source::Agent {
                role: Role::Reviewer,
                session: SessionId::new(3),
            },
        ),
    )
    .await
    .unwrap();
    opened
}

/// The host as the issues flow sees it: it records the issues it was asked to close.
struct Issues {
    closed: Mutex<Vec<u64>>,
}

impl CodeBackend for Issues {
    fn job_log(&self, _: &str, _: u64, _: &str) -> Result<String, CodeError> {
        unreachable!("the issues flow reads no job log")
    }
    fn workflow(
        &self,
        _: &str,
        _: u64,
    ) -> Result<minifactory_server::code::WorkflowText, CodeError> {
        unreachable!("the issues flow reads no workflow")
    }
    fn rerun_failed(&self, _: &str, _: u64) -> Result<(), CodeError> {
        unreachable!("the issues flow reruns no job")
    }
    fn open_change(
        &self,
        _: &minifactory_server::code::OpenChange<'_>,
    ) -> Result<minifactory_model::ChangeId, CodeError> {
        unreachable!("the issues flow opens no change")
    }
    fn update_change(
        &self,
        _: &str,
        _: &minifactory_model::ChangeId,
        _: &minifactory_model::ChangeText,
    ) -> Result<(), CodeError> {
        unreachable!("the issues flow updates no change")
    }
    fn label_change(
        &self,
        _: &str,
        _: &minifactory_model::ChangeId,
        _: &str,
    ) -> Result<(), CodeError> {
        unreachable!("the issues flow labels no change")
    }
    fn checks(
        &self,
        _: &str,
        _: &minifactory_model::ChangeId,
    ) -> Result<minifactory_model::Checks, CodeError> {
        unreachable!("the issues flow reads no checks")
    }
    fn runs(
        &self,
        _: &str,
        _: &minifactory_model::ChangeId,
    ) -> Result<minifactory_model::ChangeRuns, CodeError> {
        unreachable!("the issues flow reads no runs")
    }
    fn job_log(&self, _: &str, _: u64, _: &str) -> Result<String, CodeError> {
        unreachable!("the issues flow reads no job log")
    }
    fn workflow(
        &self,
        _: &str,
        _: u64,
    ) -> Result<minifactory_server::code::WorkflowText, CodeError> {
        unreachable!("the issues flow reads no workflow")
    }
    fn rerun_failed(&self, _: &str, _: u64) -> Result<(), CodeError> {
        unreachable!("the issues flow reruns nothing")
    }
    fn merge(
        &self,
        _: &str,
        _: &minifactory_model::ChangeId,
        _: &minifactory_model::Head,
    ) -> Result<(), CodeError> {
        unreachable!("the issues flow merges nothing")
    }
    fn mergeability(
        &self,
        _: &str,
        _: &minifactory_model::ChangeId,
    ) -> Result<minifactory_model::Mergeability, CodeError> {
        unreachable!("the issues flow reads no mergeability")
    }
    fn base(&self, _: &str) -> Result<String, CodeError> {
        unreachable!("the issues flow reads no base")
    }
    fn changed_paths(
        &self,
        _: &str,
        _: &str,
    ) -> Result<minifactory_model::research::Changed, CodeError> {
        unreachable!("the issues flow reads no paths")
    }
    fn close_issue(&self, repository: &str, number: u64) -> Result<(), CodeError> {
        assert_eq!(repository, "forgeron-sh/minifactory");
        self.closed.lock().unwrap().push(number);
        Ok(())
    }
}

#[tokio::test]
async fn a_ticket_with_a_github_issue_closes_the_issue_when_it_is_done_and_once() {
    let opened = opened();
    // A bug a user filed as issue 42: it waits in triage until the human accepts it.
    let mut definition = bug(true, Source::Human);
    if let Definition::Ticket(ticket) = &mut definition {
        ticket.source = Source::GithubIssue { number: 42 };
    }
    create(&opened.project, definition).await.unwrap();
    append(
        &opened.project,
        EntityId::Ticket(def(1)),
        1,
        Event::Ticket(TicketEvent::Accepted {
            by: HUMAN,
            at: Timestamp::from_unix_seconds(20),
        }),
    )
    .await
    .unwrap();
    let mut driven = closing(&opened.project, 1, &[def(1)]).await.unwrap();
    let issues = Arc::new(Issues {
        closed: Mutex::new(Vec::new()),
    });
    let backend: Arc<dyn CodeBackend> = issues.clone();
    let mut already = BTreeSet::new();

    let closed = minifactory_server::issues_flow::close_done(
        &opened.project,
        &backend,
        "forgeron-sh/minifactory",
        &mut already,
    )
    .await
    .unwrap();
    assert_eq!(closed, 0, "the ticket is only planned");
    driven.finish(&opened.project).await;
    for expected in [1, 0] {
        let closed = minifactory_server::issues_flow::close_done(
            &opened.project,
            &backend,
            "forgeron-sh/minifactory",
            &mut already,
        )
        .await
        .unwrap();
        assert_eq!(closed, expected);
    }
    assert_eq!(*issues.closed.lock().unwrap(), vec![42]);
}
