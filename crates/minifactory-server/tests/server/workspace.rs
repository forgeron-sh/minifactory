//! MIS-0266: the pack of files of a session is read in one transaction, so every file is
//! as of the `syncId` the pack names.

use std::sync::mpsc;

use minifactory_model::{DecisionId, Role};
use minifactory_protocol::{Definition, Workspace};

use crate::common::*;
use crate::writer::{create, opened};

fn text<'a>(pack: &'a Workspace, path: &str) -> &'a str {
    pack.files
        .iter()
        .find(|file| file.path == path)
        .map(|file| file.content.as_str())
        .unwrap_or_else(|| panic!("no {path} in the pack"))
}

#[tokio::test]
async fn a_pack_holds_files_that_all_come_from_the_sync_id_it_names() {
    let opened = opened();
    let project = opened.project.clone();
    let mut listing = mission(1, &[1]);
    listing.decided = vec![DecisionId::new(1)];
    create(&project, Definition::Mission(listing))
        .await
        .unwrap();
    let written = create(&project, Definition::Milestone(milestone(1, 1)))
        .await
        .unwrap();

    let (ready_tx, ready_rx) = mpsc::channel::<()>();
    let (go_tx, go_rx) = mpsc::channel::<()>();
    let slow = {
        let project = project.clone();
        tokio::spawn(async move {
            project
                .workspace_pausing(mis(1), Role::Coder, move || {
                    ready_tx.send(()).unwrap();
                    go_rx.recv().unwrap();
                })
                .await
        })
    };
    tokio::task::spawn_blocking(move || ready_rx.recv().unwrap())
        .await
        .unwrap();
    // The write lands while the slow read is between its `syncId` and its entities.
    let moved = create(&project, Definition::Decision(decision(1)))
        .await
        .unwrap();
    go_tx.send(()).unwrap();

    let slow = slow.await.unwrap().unwrap();
    assert!(slow.sync_id < moved.sync_id);
    assert_eq!(slow.sync_id, written.sync_id);
    assert!(text(&slow, "decisions/DEC-0001.md").contains("no such decision"));

    let fresh = project.workspace(mis(1), Role::Coder).await.unwrap();
    assert_eq!(fresh.sync_id, moved.sync_id);
    assert!(text(&fresh, "decisions/DEC-0001.md").contains("One writer per project"));
}

#[tokio::test]
async fn a_pack_of_a_mission_that_does_not_exist_is_refused() {
    let opened = opened();
    let refusal = opened
        .project
        .workspace(mis(9), Role::Coder)
        .await
        .unwrap_err();
    assert!(refusal.to_string().contains("MIS-0009"), "{refusal}");
}

mod binding {
    //! MIS-0277: a job token reads the pack of the role of its own job, a human token the
    //! pack of any role.

    use minifactory_model::Role;
    use minifactory_server::Caller;

    use crate::common::*;
    use crate::jobs::{T, anything, claim, ready, runner, scoped};
    use crate::writer::{human, opened};

    #[tokio::test]
    async fn a_job_reads_the_pack_of_its_own_role_and_not_of_another() {
        let opened = opened();
        let project = &opened.project;
        ready(project, 1, |_| {}).await;
        let job = claim(project, &runner(1), anything(), T)
            .await
            .unwrap()
            .unwrap();
        let token = scoped(&job);

        project
            .workspace_for(&token, mis(1), Role::Coder)
            .await
            .unwrap();
        let refusal = project
            .workspace_for(&token, mis(1), Role::Reviewer)
            .await
            .unwrap_err();
        let message = refusal.to_string();
        assert!(
            message.contains("coder") && message.contains("reviewer"),
            "{message}"
        );
    }

    #[tokio::test]
    async fn a_human_reads_the_pack_of_any_role() {
        let opened = opened();
        let project = &opened.project;
        ready(project, 1, |_| {}).await;
        let human: Caller = human();
        for role in [Role::Coder, Role::Reviewer, Role::Fixer] {
            project.workspace_for(&human, mis(1), role).await.unwrap();
        }
    }
}
