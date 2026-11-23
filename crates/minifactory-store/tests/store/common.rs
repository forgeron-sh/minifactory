//! Helpers shared by the store's tests. They drive the `git` binary directly, so what
//! they write and check does not depend on the store's own code.

use std::io::Write;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use minifactory_model::{
    ContentHash, Decision, DecisionEvent, DecisionId, Drive, DriveId, FixEvent, FixId, FixItem,
    FixSnapshot, Layout, Lifetime, Milestone, MilestoneEvent, MilestoneId, MilestoneSnapshot,
    Mission, MissionEvent, MissionId, MissionSnapshot, Scope, Snapshot, Timestamp, Verdict,
};
use minifactory_store::{Record, RecordOf, Store, Stored};
use tempfile::TempDir;

/// Runs git in `dir` and returns its trimmed output. Fails the test when git fails.
pub fn git(dir: &Path, args: &[&str]) -> String {
    git_with_input(dir, args, &[])
}

pub fn git_with_input(dir: &Path, args: &[&str], input: &[u8]) -> String {
    let mut child = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("GIT_AUTHOR_NAME", "test")
        .env("GIT_AUTHOR_EMAIL", "test@localhost")
        .env("GIT_COMMITTER_NAME", "test")
        .env("GIT_COMMITTER_EMAIL", "test@localhost")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

/// A git repository in a temporary directory, removed with the value.
pub struct Repo {
    _dir: TempDir,
    pub path: PathBuf,
}

impl Repo {
    pub fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("repo");
        std::fs::create_dir(&path).unwrap();
        git(&path, &["init", "-q"]);
        Self { _dir: dir, path }
    }

    pub fn store(&self) -> Store {
        Store::open(&self.path).unwrap()
    }

    pub fn git(&self, args: &[&str]) -> String {
        git(&self.path, args)
    }

    /// Where a ref points, or `None` when it does not exist.
    pub fn ref_target(&self, name: &str) -> Option<String> {
        let out = git(
            &self.path,
            &["for-each-ref", "--format=%(objectname)", name],
        );
        (!out.is_empty()).then_some(out)
    }

    /// Every ref under `refs/minifactory/`, with its target, in name order.
    pub fn minifactory_refs(&self) -> Vec<(String, String)> {
        refs_of(&self.path)
    }

    /// Writes a commit holding `event.json` and `state.json` with plumbing commands and
    /// moves `reference` to it. Returns the commit.
    pub fn write_commit(
        &self,
        reference: &str,
        parent: Option<&str>,
        event: &str,
        state: &str,
    ) -> String {
        let event_blob = git_with_input(
            &self.path,
            &["hash-object", "-w", "--stdin"],
            event.as_bytes(),
        );
        let state_blob = git_with_input(
            &self.path,
            &["hash-object", "-w", "--stdin"],
            state.as_bytes(),
        );
        let listing =
            format!("100644 blob {event_blob}\tevent.json\n100644 blob {state_blob}\tstate.json\n");
        let tree = git_with_input(&self.path, &["mktree"], listing.as_bytes());
        let mut args = vec!["commit-tree", tree.as_str(), "-m", "written by a test"];
        if let Some(parent) = parent {
            args.extend(["-p", parent]);
        }
        let commit = git(&self.path, &args);
        git(&self.path, &["update-ref", reference, &commit]);
        commit
    }

    /// Writes a whole history in the store's format, folding the records with the model,
    /// and returns the last snapshot.
    pub fn write_history<S: Stored>(&self, reference: &str, records: &[RecordOf<S>]) -> S {
        let mut parent: Option<String> = None;
        let mut snapshot: Option<S> = None;
        for record in records {
            let next = match (record, &snapshot) {
                (Record::Created(definition), None) => S::create(definition.clone()),
                (Record::Event(event), Some(current)) => current.apply(event).unwrap(),
                (Record::Created(_), Some(_)) | (Record::Event(_), None) => {
                    panic!("a history starts with its creation, then events")
                }
            };
            let commit = self.write_commit(
                reference,
                parent.as_deref(),
                &serde_json::to_string(record).unwrap(),
                &serde_json::to_string(&next).unwrap(),
            );
            parent = Some(commit);
            snapshot = Some(next);
        }
        snapshot.unwrap()
    }
}

pub fn refs_of(path: &Path) -> Vec<(String, String)> {
    let out = git(
        path,
        &[
            "for-each-ref",
            "--format=%(refname) %(objectname)",
            "refs/minifactory/",
        ],
    );
    out.lines()
        .filter_map(|line| line.split_once(' '))
        .map(|(name, target)| (name.to_owned(), target.to_owned()))
        .collect()
}

// Entities of a small mission: MIS-0001 with milestones MIL-0001 and MIL-0002.

pub fn mis(n: u32) -> MissionId {
    MissionId::new(n)
}

pub fn mil(n: u32) -> MilestoneId {
    MilestoneId::new(n)
}

pub fn fix(n: u32) -> FixId {
    FixId::new(n)
}

pub fn hash(text: &str) -> ContentHash {
    text.parse().unwrap()
}

pub fn at(seconds: u64) -> Timestamp {
    Timestamp::from_unix_seconds(seconds)
}

pub fn mission(milestones: &[u32]) -> Mission {
    let mut mission = Mission::new(mis(1), "Store");
    mission.milestones = milestones.iter().copied().map(mil).collect();
    mission
}

pub fn milestone(n: u32) -> Milestone {
    Milestone::new(
        mil(n),
        mis(1),
        NonZeroU32::new(n).unwrap(),
        format!("milestone {n}"),
    )
}

pub fn fix_item(n: u32, round: u8) -> FixItem {
    FixItem::new(fix(n), mis(1), round, format!("finding {n}"))
}

pub fn decision(n: u32) -> Decision {
    Decision::new(DecisionId::new(n), "One ref per entity")
}

pub fn drive(n: u32) -> Drive {
    Drive::new(
        DriveId::new(n),
        "references",
        Scope::Shared,
        Lifetime::Permanent,
        Layout::Free,
    )
}

/// The four steps of a milestone.
pub fn milestone_events(n: u32) -> Vec<MilestoneEvent> {
    let milestone = mil(n);
    vec![
        MilestoneEvent::Started { milestone },
        MilestoneEvent::TestsWritten {
            milestone,
            tests: hash("aa"),
        },
        MilestoneEvent::ImplementationDone {
            milestone,
            tree: hash("bb"),
        },
        MilestoneEvent::Done {
            milestone,
            at: at(10),
        },
    ]
}

pub fn mission_history() -> Vec<RecordOf<MissionSnapshot>> {
    vec![
        Record::Created(mission(&[1, 2])),
        Record::Event(MissionEvent::Validated { mission: mis(1) }),
        Record::Event(MissionEvent::Started { mission: mis(1) }),
        Record::Event(MissionEvent::ReviewRequested { mission: mis(1) }),
        Record::Event(MissionEvent::Verdict {
            mission: mis(1),
            verdict: Verdict::NotValid,
        }),
    ]
}

pub fn milestone_history(n: u32) -> Vec<RecordOf<MilestoneSnapshot>> {
    let mut records = vec![Record::Created(milestone(n))];
    records.extend(milestone_events(n).into_iter().map(Record::Event));
    records
}

pub fn fix_history(n: u32) -> Vec<RecordOf<FixSnapshot>> {
    vec![
        Record::Created(fix_item(n, 1)),
        Record::Event(FixEvent::Started { item: fix(n) }),
        Record::Event(FixEvent::Done {
            item: fix(n),
            at: at(20),
        }),
    ]
}

pub fn decision_history(n: u32) -> Vec<RecordOf<Decision>> {
    vec![
        Record::Created(decision(n)),
        Record::Event(DecisionEvent::Accepted {
            decision: DecisionId::new(n),
        }),
    ]
}

pub fn drive_history(n: u32) -> Vec<RecordOf<Drive>> {
    vec![Record::Created(drive(n))]
}
