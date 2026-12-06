//! MIS-0255 milestone 2: the changed set of a read comes from the code host's history since
//! the commit of the last check.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use minifactory_model::research::{
    Changed, Periods, Research, ResearchKind, Source, StaleReason, Staleness,
};
use minifactory_model::{
    ChangeId, ChangeRuns, ChangeText, Checks, Head, Mergeability, ResearchId, Role, Timestamp,
};
use minifactory_server::code::{CodeBackend, CodeError, OpenChange, WorkflowText};
use minifactory_server::research_flow::{CODE_UNREADABLE, ChangedSources};

/// A host whose history is a fixed answer, counting the times it is asked.
struct History {
    answer: Result<Changed, CodeError>,
    calls: AtomicUsize,
}

fn nothing<T>() -> Result<T, CodeError> {
    Err(CodeError::Unreachable {
        host: "fake",
        cause: "not part of the test".to_owned(),
    })
}

impl CodeBackend for History {
    fn close_issue(&self, _: &str, _: u64) -> Result<(), CodeError> {
        Ok(())
    }
    fn open_change(&self, _: &OpenChange<'_>) -> Result<ChangeId, CodeError> {
        nothing()
    }
    fn update_change(&self, _: &str, _: &ChangeId, _: &ChangeText) -> Result<(), CodeError> {
        nothing()
    }
    fn label_change(&self, _: &str, _: &ChangeId, _: &str) -> Result<(), CodeError> {
        nothing()
    }
    fn checks(&self, _: &str, _: &ChangeId) -> Result<Checks, CodeError> {
        nothing()
    }
    fn runs(&self, _: &str, _: &ChangeId) -> Result<ChangeRuns, CodeError> {
        nothing()
    }
    fn job_log(&self, _: &str, _: u64, _: &str) -> Result<String, CodeError> {
        nothing()
    }
    fn workflow(&self, _: &str, _: u64) -> Result<WorkflowText, CodeError> {
        nothing()
    }
    fn rerun_failed(&self, _: &str, _: u64) -> Result<(), CodeError> {
        nothing()
    }
    fn merge(&self, _: &str, _: &ChangeId, _: &Head) -> Result<(), CodeError> {
        nothing()
    }
    fn mergeability(&self, _: &str, _: &ChangeId) -> Result<Mergeability, CodeError> {
        nothing()
    }
    fn base(&self, _: &str) -> Result<String, CodeError> {
        nothing()
    }
    fn changed_paths(&self, _: &str, _: &str) -> Result<Changed, CodeError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.answer.clone()
    }
}

fn host(answer: Result<Changed, CodeError>) -> (Arc<History>, ChangedSources) {
    let fake = Arc::new(History {
        answer,
        calls: AtomicUsize::new(0),
    });
    let backend: Arc<dyn CodeBackend> = fake.clone();
    (fake, ChangedSources::new(backend, "acme/app"))
}

fn changed(paths: &[&str], renamed: &[(&str, &str)]) -> Changed {
    Changed {
        paths: paths.iter().map(|p| (*p).to_owned()).collect(),
        renamed: renamed
            .iter()
            .map(|(old, new)| ((*old).to_owned(), (*new).to_owned()))
            .collect(),
        entries: Vec::new(),
    }
}

/// A survey checked at commit X, a day after the epoch.
fn citing(path: &str) -> Research {
    let mut research = Research::new(
        ResearchId::new(1),
        "Layout",
        "The code is laid out by crate.",
        ResearchKind::Survey,
        vec![Source::Path {
            path: path.to_owned(),
        }],
        Role::Steward,
        Timestamp::from_unix_seconds(86_400),
        Vec::new(),
    )
    .unwrap();
    research.commit = Some("X".to_owned());
    research
}

fn soon() -> Timestamp {
    Timestamp::from_unix_seconds(2 * 86_400)
}

#[tokio::test]
async fn a_changed_cited_path_makes_the_entry_stale_and_another_file_does_not() {
    let (_, flow) = host(Ok(changed(&["src/a.rs"], &[])));
    let judged = flow
        .staleness(&citing("src/a.rs"), soon(), &Periods::default())
        .await;
    assert_eq!(
        judged.staleness,
        Staleness::Stale(StaleReason::SourceChanged {
            source: "src/a.rs".to_owned()
        })
    );
    assert_eq!(judged.note, None);

    let (_, flow) = host(Ok(changed(&["src/b.rs"], &[])));
    let judged = flow
        .staleness(&citing("src/a.rs"), soon(), &Periods::default())
        .await;
    assert_eq!(judged.staleness, Staleness::Current);
}

#[tokio::test]
async fn a_renamed_path_and_a_directory_with_a_changed_file_below_it_are_stale() {
    let (_, flow) = host(Ok(changed(&["src/new.rs"], &[("src/a.rs", "src/new.rs")])));
    let judged = flow
        .staleness(&citing("src/a.rs"), soon(), &Periods::default())
        .await;
    assert!(judged.staleness.is_stale());

    let (_, flow) = host(Ok(changed(&["src/deep/x.rs"], &[])));
    let judged = flow
        .staleness(&citing("src/"), soon(), &Periods::default())
        .await;
    assert!(judged.staleness.is_stale());
}

#[tokio::test]
async fn an_unreachable_host_leaves_age_and_a_note() {
    let (_, flow) = host(nothing());
    let judged = flow
        .staleness(&citing("src/a.rs"), soon(), &Periods::default())
        .await;
    assert_eq!(judged.staleness, Staleness::Current);
    assert_eq!(judged.note, Some(CODE_UNREADABLE));

    let late = Timestamp::from_unix_seconds(400 * 86_400);
    let judged = flow
        .staleness(&citing("src/a.rs"), late, &Periods::default())
        .await;
    assert!(matches!(
        judged.staleness,
        Staleness::Stale(StaleReason::Period { .. })
    ));
}

#[tokio::test]
async fn ten_reads_at_one_commit_ask_the_host_once() {
    let (fake, flow) = host(Ok(changed(&[], &[])));
    let entry = citing("src/a.rs");
    for _ in 0..10 {
        flow.staleness(&entry, soon(), &Periods::default()).await;
    }
    assert_eq!(fake.calls.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn stale_among_uses_each_entrys_own_history() {
    let (_, flow) = host(Ok(changed(&["src/a.rs"], &[])));
    let (a, mut b) = (citing("src/a.rs"), citing("src/b.rs"));
    b.id = ResearchId::new(2);
    let stale = flow
        .stale_among([&a, &b], soon(), &Periods::default())
        .await;
    assert_eq!(stale, vec![ResearchId::new(1)]);
}
