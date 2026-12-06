//! MIS-0285 milestone 1: a job bound to the project. It has the kind `triage` and no
//! mission, a runner claims it like any job, and its token acts as the role `triage` on
//! the tickets of its batch, its own questions and draft deliveries, and on nothing else.

use minifactory_model::note::{Actor, Effort, Evidence, NoteAuthor, NoteScope, Priority, Severity};
use minifactory_model::schedule::JobKind;
use minifactory_model::{
    Advice, Delivery, DeliveryId, EntityId, HumanForm, Origin, Properties, Question, QuestionId,
    Role, SessionId, Source, Ticket, TicketEvent, TicketId, TicketType, Timestamp,
};
use minifactory_protocol::{
    Append, ChangeSettings, Command, Create, Definition, Event, Job, JobScope, Numbering, Refusal,
    Release,
};
use minifactory_server::{Caller, Project, Work};

use crate::jobs::{T, anything, claim, jobs, ready, runner};
use crate::writer::{create, human, opened};

const HUMAN: Role = Role::Human(HumanForm::Terminal);

pub(crate) fn at(seconds: u64) -> Timestamp {
    Timestamp::from_unix_seconds(seconds)
}

pub(crate) fn bug(number: u32) -> TicketId {
    TicketId::new(TicketType::Bug, number)
}

/// A ticket an agent wrote, so it waits in triage.
pub(crate) fn written(number: u32) -> Definition {
    Definition::Ticket(
        Ticket::write(
            bug(number),
            "A ticket",
            "",
            NoteScope::Project,
            NoteAuthor {
                role: Role::Reviewer,
                session: Some(SessionId::new(3)),
            },
            None,
            vec![],
            Priority::High,
            Source::Agent {
                role: Role::Reviewer,
                session: SessionId::new(3),
            },
            Properties::Bug {
                severity: Severity::High,
                effort: Effort::S,
                evidence: Evidence::Reproduced,
                actor: Actor::NormalUse,
            },
            at(10 + u64::from(number)),
        )
        .unwrap(),
    )
}

/// What `minifactory run --triage` sends.
async fn release_triage(project: &Project) {
    let release = Release {
        missions: Vec::new(),
        triage: true,
    };
    project
        .write(human(), Work::Release(release))
        .await
        .unwrap();
}

/// The triage job of a project with `tickets` tickets in triage, claimed by a runner.
pub(crate) async fn claimed(project: &Project, tickets: u32) -> Job {
    for number in 1..=tickets {
        create(project, written(number)).await.unwrap();
    }
    release_triage(project).await;
    // A mission's job may go first: priority puts the work nearest to the merge first.
    for runner_number in 1..=3 {
        let job = claim(project, &runner(runner_number), anything(), T)
            .await
            .unwrap()
            .expect("a job is claimed");
        if job.kind == JobKind::Triage {
            return job;
        }
    }
    panic!("the triage job was not claimed")
}

pub(crate) fn scoped(job: &Job) -> Caller {
    Caller::job(
        format!("tok-job-{}", job.id),
        JobScope {
            job: job.id,
            mission: job.mission,
            session: job.session,
        },
    )
}

async fn send(
    project: &Project,
    job: &Job,
    id: TicketId,
    event: TicketEvent,
) -> Result<(), Refusal> {
    let sequence = project
        .entity(EntityId::Ticket(id))
        .await
        .unwrap()
        .unwrap()
        .sequence;
    let work = Work::Command(Command::Append(Append {
        actor: Role::Triage,
        id: EntityId::Ticket(id),
        sequence,
        event: Event::Ticket(event),
    }));
    project.write(scoped(job), work).await.map(|_| ())
}

fn recommends() -> TicketEvent {
    TicketEvent::Recommended {
        by: Role::Triage,
        at: at(T),
        advice: Advice::Accept {
            priority: Priority::Low,
        },
    }
}

#[tokio::test]
async fn a_triage_job_has_the_kind_triage_and_no_mission_and_a_runner_claims_it() {
    let opened = opened();
    let job = claimed(&opened.project, 2).await;
    assert_eq!(job.kind, JobKind::Triage);
    assert_eq!(job.mission, None);
    assert_eq!(job.needs.role, Role::Triage);
    assert_eq!(job.batch, vec![bug(1), bug(2)]);
    let all = jobs(&opened.project).await;
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].mission, None);
    assert_eq!(all[0].state, "leased");
}

#[tokio::test]
async fn a_mission_job_keeps_its_mission_beside_a_triage_job() {
    let opened = opened();
    ready(&opened.project, 1, |_| {}).await;
    create(&opened.project, written(1)).await.unwrap();
    release_triage(&opened.project).await;
    let all = jobs(&opened.project).await;
    assert_eq!(all.len(), 2);
    assert_eq!(all.iter().filter(|job| job.mission.is_some()).count(), 1);
    assert_eq!(all.iter().filter(|job| job.mission.is_none()).count(), 1);
}

#[tokio::test]
async fn the_token_of_a_triage_job_recommends_on_a_ticket_of_its_batch() {
    let opened = opened();
    let job = claimed(&opened.project, 2).await;
    send(&opened.project, &job, bug(1), recommends())
        .await
        .unwrap();
}

#[tokio::test]
async fn the_token_of_a_triage_job_is_refused_on_a_ticket_outside_its_batch() {
    let opened = opened();
    let job = claimed(&opened.project, 1).await;
    // Written after the batch was made.
    create(&opened.project, written(2)).await.unwrap();
    let refused = send(&opened.project, &job, bug(2), recommends())
        .await
        .unwrap_err();
    assert!(matches!(refused, Refusal::Forbidden { .. }), "{refused:?}");
}

#[tokio::test]
async fn the_token_of_a_triage_job_asks_a_question_at_the_project_scope() {
    let opened = opened();
    let job = claimed(&opened.project, 1).await;
    let question = Question::write(
        QuestionId::new(1),
        NoteAuthor {
            role: Role::Triage,
            session: Some(job.session),
        },
        None,
        NoteScope::Project,
        false,
        vec![],
        "Is this still wanted?",
        vec![],
        at(T),
    )
    .unwrap();
    let work = Work::Command(Command::Create(Create {
        actor: Role::Triage,
        numbering: Numbering::Next,
        definition: Definition::Question(question),
    }));
    opened.project.write(scoped(&job), work).await.unwrap();
}

#[tokio::test]
async fn the_token_of_a_triage_job_writes_a_draft_delivery_of_its_own_origin_only() {
    let opened = opened();
    let job = claimed(&opened.project, 1).await;
    let make = |origin| {
        Work::Command(Command::Create(Create {
            actor: Role::Triage,
            numbering: Numbering::Next,
            definition: Definition::Delivery(
                Delivery::new(DeliveryId::new(1), "Title", "Goal", origin, None).unwrap(),
            ),
        }))
    };
    let refused = opened
        .project
        .write(scoped(&job), make(Origin::Human))
        .await
        .unwrap_err();
    assert!(matches!(refused, Refusal::Forbidden { .. }), "{refused:?}");
    opened
        .project
        .write(scoped(&job), make(Origin::Triage))
        .await
        .unwrap();
}

#[tokio::test]
async fn the_token_of_a_triage_job_is_refused_on_a_mission_and_on_anything_else() {
    let opened = opened();
    ready(&opened.project, 1, |_| {}).await;
    let job = claimed(&opened.project, 1).await;
    let mission = crate::common::mission(2, &[]);
    let work = Work::Command(Command::Create(Create {
        actor: Role::Triage,
        numbering: Numbering::Next,
        definition: Definition::Mission(mission),
    }));
    assert!(opened.project.write(scoped(&job), work).await.is_err());
    // An event on the mission that exists.
    let sequence = opened
        .project
        .entity(EntityId::Mission(crate::common::mis(1)))
        .await
        .unwrap()
        .unwrap()
        .sequence;
    let work = Work::Command(Command::Append(Append {
        actor: Role::Triage,
        id: EntityId::Mission(crate::common::mis(1)),
        sequence,
        event: Event::Mission(minifactory_model::MissionEvent::Validated {
            mission: crate::common::mis(1),
        }),
    }));
    let refused = opened.project.write(scoped(&job), work).await.unwrap_err();
    assert!(matches!(refused, Refusal::Forbidden { .. }), "{refused:?}");
    // Settings are the human's.
    let work = Work::Command(Command::ChangeSettings(ChangeSettings {
        actor: HUMAN,
        setting: minifactory_model::Setting::SessionsAtOnce(3),
    }));
    assert!(opened.project.write(scoped(&job), work).await.is_err());
    // It claims nothing.
    assert!(
        claim(&opened.project, &scoped(&job), anything(), T)
            .await
            .is_err()
    );
    // A ticket created by it: it recommends on tickets, it does not write them.
    let work = Work::Command(Command::Create(Create {
        actor: Role::Triage,
        numbering: Numbering::Next,
        definition: written(9),
    }));
    assert!(opened.project.write(scoped(&job), work).await.is_err());
}

#[tokio::test]
async fn a_ticket_the_human_moved_while_the_job_waited_is_no_longer_the_jobs_to_treat() {
    let opened = opened();
    let job = claimed(&opened.project, 2).await;
    let sequence = opened
        .project
        .entity(EntityId::Ticket(bug(1)))
        .await
        .unwrap()
        .unwrap()
        .sequence;
    let work = Work::Command(Command::Append(Append {
        actor: HUMAN,
        id: EntityId::Ticket(bug(1)),
        sequence,
        event: Event::Ticket(TicketEvent::WontDo {
            by: HUMAN,
            at: at(T),
            reason: "no".to_owned(),
        }),
    }));
    opened.project.write(human(), work).await.unwrap();
    let refused = send(&opened.project, &job, bug(1), recommends())
        .await
        .unwrap_err();
    assert!(matches!(refused, Refusal::Forbidden { .. }), "{refused:?}");
    send(&opened.project, &job, bug(2), recommends())
        .await
        .unwrap();
}
