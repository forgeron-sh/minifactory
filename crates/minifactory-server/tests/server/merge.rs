//! MIS-0158: a valid verdict with green checks makes the server squash-merge the change,
//! a mission that asks for a human waits for one, and a conflict is a merge round. GitHub
//! is never called: a backend that answers what the test sets stands behind the trait.

use std::sync::{Arc, Mutex};

use minifactory_model::{
    Board, ChangeId, ChangeRuns, ChangeText, CheckJob, CheckRun, Checks, ChecksOutcome,
    Declaration, EntityId, FixId, Head, Mergeability, MissionEvent, MissionState, Role, RunState,
};
use minifactory_protocol::{
    Allocate, Command, Entity, Event, GroupWrite, Kind, Recorded, TokenKind, Version,
};
use minifactory_server::Project;
use minifactory_server::Work;
use minifactory_server::change_flow::open_change_for;
use minifactory_server::checks_flow::{self, Seen};
use minifactory_server::code::{CodeBackend, CodeError, OpenChange, WorkflowText};
use minifactory_server::merge_flow::{self, Merging};

use crate::common::*;
use crate::github::{drive_to_review, drive_to_review_of, state};
use crate::writer::{human, opened};

const HEAD: &str = "head1";

struct Fake {
    state: Mutex<RunState>,
    mergeability: Mutex<Mergeability>,
    merged: Mutex<Vec<Head>>,
    /// The head the host reports now.
    head: Mutex<String>,
}

impl Fake {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            state: Mutex::new(RunState::Passed),
            mergeability: Mutex::new(Mergeability::Clean),
            merged: Mutex::new(Vec::new()),
            head: Mutex::new(HEAD.to_owned()),
        })
    }

    fn merges(&self) -> usize {
        self.merged.lock().unwrap().len()
    }
}

impl CodeBackend for Fake {
    fn open_change(&self, _: &OpenChange<'_>) -> Result<ChangeId, CodeError> {
        Ok(ChangeId::new("7").unwrap())
    }
    fn update_change(&self, _: &str, _: &ChangeId, _: &ChangeText) -> Result<(), CodeError> {
        Ok(())
    }
    fn label_change(&self, _: &str, _: &ChangeId, _: &str) -> Result<(), CodeError> {
        Ok(())
    }
    fn checks(&self, _: &str, _: &ChangeId) -> Result<Checks, CodeError> {
        Ok(Checks {
            head: Head(HEAD.to_owned()),
            outcome: ChecksOutcome::Passed,
        })
    }
    fn runs(&self, _: &str, _: &ChangeId) -> Result<ChangeRuns, CodeError> {
        let head = Head(self.head.lock().unwrap().clone());
        Ok(ChangeRuns {
            head: head.clone(),
            runs: vec![CheckRun {
                run: 1,
                head,
                jobs: vec![CheckJob {
                    name: "check".to_owned(),
                    state: *self.state.lock().unwrap(),
                }],
            }],
        })
    }
    fn job_log(&self, _: &str, _: u64, _: &str) -> Result<String, CodeError> {
        Ok(String::new())
    }
    fn workflow(&self, _: &str, _: u64) -> Result<WorkflowText, CodeError> {
        Ok(WorkflowText {
            path: String::new(),
            text: String::new(),
        })
    }
    fn rerun_failed(&self, _: &str, _: u64) -> Result<(), CodeError> {
        Ok(())
    }
    fn merge(&self, _: &str, _: &ChangeId, head: &Head) -> Result<(), CodeError> {
        self.merged.lock().unwrap().push(head.clone());
        Ok(())
    }
    fn mergeability(&self, _: &str, _: &ChangeId) -> Result<Mergeability, CodeError> {
        Ok(*self.mergeability.lock().unwrap())
    }
    fn base(&self, _: &str) -> Result<String, CodeError> {
        Ok("main".to_owned())
    }
    fn changed_paths(
        &self,
        _: &str,
        _: &str,
    ) -> Result<minifactory_model::research::Changed, CodeError> {
        Ok(Default::default())
    }
}

async fn board(project: &Project) -> Board {
    let Some(minifactory_protocol::Versioned {
        entity: Entity::Mission(snapshot),
        ..
    }) = project.entity(EntityId::Mission(mis(1))).await.unwrap()
    else {
        panic!("no mission");
    };
    let mut milestones = Vec::new();
    for versioned in project.entities(Kind::Milestone).await.unwrap() {
        if let Entity::Milestone(found) = versioned.entity {
            milestones.push(found);
        }
    }
    let mut fixes = Vec::new();
    for versioned in project.entities(Kind::Fix).await.unwrap() {
        if let Entity::Fix(found) = versioned.entity {
            fixes.push(found);
        }
    }
    Board::from_snapshots(snapshot, milestones, fixes).unwrap()
}

/// Writes `declaration` on mission 1 as `actor`, through `caller`.
async fn declare(
    project: &Project,
    caller: minifactory_server::Caller,
    actor: Role,
    d: Declaration,
) {
    let group = board(project).await.decide(&d).unwrap();
    let mut read = Vec::new();
    for id in group.entities() {
        let sequence = project.entity(id).await.unwrap().map_or(0, |v| v.sequence);
        read.push(Version { id, sequence });
    }
    project
        .write(
            caller,
            Work::Command(Command::Group(GroupWrite {
                actor,
                mission: mis(1),
                changes: group,
                read,
            })),
        )
        .await
        .unwrap();
}

async fn allocated(project: &Project) -> FixId {
    match project
        .write(
            reviewer(),
            Work::Command(Command::Allocate(Allocate {
                kind: Kind::Fix,
                ticket_type: None,
            })),
        )
        .await
        .unwrap()
    {
        minifactory_server::Done::Allocated(allocated) => match allocated.id {
            EntityId::Fix(id) => id,
            other => panic!("{other:?}"),
        },
        other => panic!("{other:?}"),
    }
}

fn reviewer() -> minifactory_server::Caller {
    minifactory_server::Caller::new("tok-reviewer", TokenKind::Runner)
}

/// Mission 1 in `review`, its change open and its checks passed.
async fn in_review(
    of: Option<minifactory_model::Mission>,
) -> (crate::writer::Opened, Arc<Fake>, Arc<dyn CodeBackend>) {
    let opened = opened();
    match of {
        Some(of) => drive_to_review_of(&opened.project, of).await,
        None => drive_to_review(&opened.project).await,
    }
    let fake = Fake::new();
    let backend: Arc<dyn CodeBackend> = fake.clone();
    assert!(
        open_change_for(&opened.project, &backend, "acme/app", mis(1))
            .await
            .unwrap()
    );
    let seen = checks_flow::refresh(&opened.project, &backend, "acme/app", &[], mis(1), None)
        .await
        .unwrap();
    assert_eq!(seen, Seen::Passed);
    assert_eq!(state(&opened.project).await, MissionState::Review);
    (opened, fake, backend)
}

async fn look(project: &Project, backend: &Arc<dyn CodeBackend>) -> Merging {
    merge_flow::merge_for(project, backend, "acme/app", &[], mis(1))
        .await
        .unwrap()
}

async fn merged_events(project: &Project) -> usize {
    project
        .history(EntityId::Mission(mis(1)))
        .await
        .unwrap()
        .into_iter()
        .filter(|logged| {
            matches!(
                logged.record,
                Recorded::Event(Event::Mission(MissionEvent::Merged { .. }))
            )
        })
        .count()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_valid_verdict_with_green_checks_merges_by_squash_once() {
    let (opened, fake, backend) = in_review(None).await;
    let project = &opened.project;
    declare(project, reviewer(), Role::Reviewer, Declaration::Valid).await;
    assert_eq!(state(project).await, MissionState::Done);

    assert_eq!(look(project, &backend).await, Merging::Merged);

    assert_eq!(fake.merges(), 1);
    assert_eq!(*fake.merged.lock().unwrap(), [Head(HEAD.to_owned())]);
    assert_eq!(state(project).await, MissionState::Done);
    assert_eq!(merged_events(project).await, 1);
    assert_eq!(look(project, &backend).await, Merging::NotWaiting);
    assert_eq!(fake.merges(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_red_check_stops_the_merge_of_a_valid_verdict() {
    let (opened, fake, backend) = in_review(None).await;
    let project = &opened.project;
    declare(project, reviewer(), Role::Reviewer, Declaration::Valid).await;
    *fake.state.lock().unwrap() = RunState::Failed;

    assert_eq!(look(project, &backend).await, Merging::ChecksNotGreen);
    *fake.state.lock().unwrap() = RunState::Pending;
    assert_eq!(look(project, &backend).await, Merging::ChecksNotGreen);

    assert_eq!(fake.merges(), 0);
    assert_eq!(merged_events(project).await, 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_verdict_that_is_not_valid_merges_nothing() {
    let (opened, fake, backend) = in_review(None).await;
    let project = &opened.project;
    declare(
        project,
        reviewer(),
        Role::Reviewer,
        Declaration::NotValid {
            findings: vec![minifactory_model::Finding {
                title: "a defect".to_owned(),
                body: "body".to_owned(),
            }],
            fixes: vec![allocated(project).await],
        },
    )
    .await;

    assert_eq!(state(project).await, MissionState::Running);
    assert_eq!(look(project, &backend).await, Merging::NotWaiting);
    assert_eq!(fake.merges(), 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_mission_that_asks_for_a_human_waits_and_the_approval_merges_it() {
    let mut gated = mission(1, &[1]);
    gated.human_gate = true;
    let (opened, fake, backend) = in_review(Some(gated)).await;
    let project = &opened.project;
    declare(project, reviewer(), Role::Reviewer, Declaration::Valid).await;
    assert_eq!(state(project).await, MissionState::Human);
    assert_eq!(look(project, &backend).await, Merging::NotWaiting);
    assert_eq!(fake.merges(), 0);

    // The reviewer cannot approve in the human's place.
    let group = minifactory_model::Group::new(vec![minifactory_model::Change::Mission(
        MissionEvent::HumanApproved { mission: mis(1) },
    )]);
    let sequence = project
        .entity(EntityId::Mission(mis(1)))
        .await
        .unwrap()
        .unwrap()
        .sequence;
    let refused = project
        .write(
            reviewer(),
            Work::Command(Command::Group(GroupWrite {
                actor: Role::Reviewer,
                mission: mis(1),
                changes: group,
                read: vec![Version {
                    id: EntityId::Mission(mis(1)),
                    sequence,
                }],
            })),
        )
        .await;
    assert!(refused.is_err());
    assert_eq!(state(project).await, MissionState::Human);

    let approved = minifactory_model::Group::new(vec![minifactory_model::Change::Mission(
        MissionEvent::HumanApproved { mission: mis(1) },
    )]);
    project
        .write(
            human(),
            Work::Command(Command::Group(GroupWrite {
                actor: HUMAN,
                mission: mis(1),
                changes: approved,
                read: vec![Version {
                    id: EntityId::Mission(mis(1)),
                    sequence,
                }],
            })),
        )
        .await
        .unwrap();
    assert_eq!(state(project).await, MissionState::Done);

    assert_eq!(look(project, &backend).await, Merging::Merged);
    assert_eq!(fake.merges(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_request_for_changes_at_the_human_gate_returns_the_mission_to_the_coder() {
    let mut gated = mission(1, &[1]);
    gated.human_gate = true;
    let (opened, fake, backend) = in_review(Some(gated)).await;
    let project = &opened.project;
    declare(project, reviewer(), Role::Reviewer, Declaration::Valid).await;
    assert_eq!(state(project).await, MissionState::Human);

    declare(
        project,
        human(),
        HUMAN,
        Declaration::NotValid {
            findings: vec![minifactory_model::Finding {
                title: "rename it".to_owned(),
                body: "the name is wrong".to_owned(),
            }],
            fixes: vec![allocated(project).await],
        },
    )
    .await;

    assert_eq!(state(project).await, MissionState::Running);
    assert_eq!(look(project, &backend).await, Merging::NotWaiting);
    assert_eq!(fake.merges(), 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_conflict_the_host_reports_is_a_merge_round_not_a_merge() {
    let (opened, fake, backend) = in_review(None).await;
    let project = &opened.project;
    declare(project, reviewer(), Role::Reviewer, Declaration::Valid).await;
    *fake.mergeability.lock().unwrap() = Mergeability::Conflicting;

    assert_eq!(look(project, &backend).await, Merging::Conflicted);

    assert_eq!(fake.merges(), 0);
    assert_eq!(state(project).await, MissionState::Running);
    let Some(minifactory_protocol::Versioned {
        entity: Entity::Mission(snapshot),
        ..
    }) = project.entity(EntityId::Mission(mis(1))).await.unwrap()
    else {
        panic!("no mission");
    };
    assert_eq!(snapshot.merge_rounds, 1);
    assert!(snapshot.merge_fix.is_some());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_change_the_host_has_not_worked_out_waits() {
    let (opened, fake, backend) = in_review(None).await;
    let project = &opened.project;
    declare(project, reviewer(), Role::Reviewer, Declaration::Valid).await;
    *fake.mergeability.lock().unwrap() = Mergeability::Unknown;

    assert_eq!(look(project, &backend).await, Merging::Unknown);
    assert_eq!(fake.merges(), 0);
    assert_eq!(state(project).await, MissionState::Done);
}

#[tokio::test(flavor = "multi_thread")]
async fn only_the_server_writes_a_merge() {
    let (opened, _fake, _backend) = in_review(None).await;
    let project = &opened.project;
    declare(project, reviewer(), Role::Reviewer, Declaration::Valid).await;
    let sequence = project
        .entity(EntityId::Mission(mis(1)))
        .await
        .unwrap()
        .unwrap()
        .sequence;
    let forged = minifactory_model::Group::new(vec![minifactory_model::Change::Mission(
        MissionEvent::Merged { mission: mis(1) },
    )]);
    let refused = project
        .write(
            reviewer(),
            Work::Command(Command::Group(GroupWrite {
                actor: Role::Coder,
                mission: mis(1),
                changes: forged,
                read: vec![Version {
                    id: EntityId::Mission(mis(1)),
                    sequence,
                }],
            })),
        )
        .await;
    assert!(refused.is_err());
    assert_eq!(merged_events(project).await, 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_push_after_the_review_is_not_merged_unreviewed() {
    let (opened, fake, backend) = in_review(None).await;
    let project = &opened.project;
    declare(project, reviewer(), Role::Reviewer, Declaration::Valid).await;
    *fake.head.lock().unwrap() = "pushed-later".to_owned();

    assert_eq!(look(project, &backend).await, Merging::HeadMoved);
    assert_eq!(fake.merges(), 0);
}
