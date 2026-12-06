//! MIS-0285 milestone 3: the project pack of a triage job. The token of the job reads the
//! files of its own batch and the project's lists, no mission's pack, and no job but a
//! triage job reads it.

use minifactory_model::{Delivery, DeliveryId, Origin};
use minifactory_protocol::Definition;
use minifactory_server::Work;

use crate::jobs::{T, anything, claim, ready, runner};
use crate::triage_job::{claimed, scoped, written};
use crate::writer::{create, human, opened};

fn paths(files: &[minifactory_protocol::WorkspaceFile]) -> Vec<&str> {
    files.iter().map(|file| file.path.as_str()).collect()
}

#[tokio::test]
async fn the_pack_of_a_triage_job_holds_its_batch_and_the_open_missions_and_deliveries() {
    let opened = opened();
    let project = &opened.project;
    ready(project, 1, |mission| {
        mission.title = "Open mission".to_owned()
    })
    .await;
    let delivery =
        Delivery::new(DeliveryId::new(1), "A draft", "Goal", Origin::Human, None).unwrap();
    create(project, Definition::Delivery(delivery))
        .await
        .unwrap();
    let job = claimed(project, 2).await;
    // Written after the batch was made: it is not in the pack.
    create(project, written(9)).await.unwrap();
    let pack = project.triage_workspace_for(&scoped(&job)).await.unwrap();
    let held = paths(&pack.files);
    assert!(held.contains(&"tickets/DEF-0001.md"), "{held:?}");
    assert!(held.contains(&"tickets/DEF-0002.md"), "{held:?}");
    assert!(!held.contains(&"tickets/DEF-0009.md"), "{held:?}");
    let list = |name: &str| {
        pack.files
            .iter()
            .find(|file| file.path == name)
            .unwrap_or_else(|| panic!("no {name} in {held:?}"))
            .content
            .clone()
    };
    assert!(list("missions.md").contains("Open mission"));
    assert!(list("deliveries.md").contains("A draft"));
    assert!(pack.files.iter().all(|file| file.read_only));
}

#[tokio::test]
async fn only_a_triage_job_reads_the_project_pack() {
    let opened = opened();
    let project = &opened.project;
    ready(project, 1, |_| {}).await;
    // The mission's job goes first: it is the one with a mission.
    let job = claim(project, &runner(1), anything(), T)
        .await
        .unwrap()
        .expect("the mission's job");
    assert!(job.mission.is_some());
    let refused = project
        .triage_workspace_for(&scoped(&job))
        .await
        .unwrap_err();
    assert!(
        matches!(refused, minifactory_protocol::Refusal::Forbidden { .. }),
        "{refused:?}"
    );
    // A runner's token is no job's.
    assert!(project.triage_workspace_for(&runner(2)).await.is_err());
    // The human may look at it while a triage job is open.
    create(project, written(1)).await.unwrap();
    let release = minifactory_protocol::Release {
        missions: Vec::new(),
        triage: true,
    };
    project
        .write(human(), Work::Release(release))
        .await
        .unwrap();
    let pack = project.triage_workspace_for(&human()).await.unwrap();
    assert!(paths(&pack.files).contains(&"tickets/DEF-0001.md"));
}
