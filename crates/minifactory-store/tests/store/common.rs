//! Helpers shared by the store's tests. They drive the `git` binary directly, so what
//! they write and check does not depend on the store's own code.

use std::io::Write;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

use minifactory_model::{
    ContentHash, Decision, DecisionEvent, DecisionId, Declaration, Drive, DriveId, Finding,
    FixEvent, FixId, FixItem, FixSnapshot, HumanForm, Layout, Milestone, MilestoneEvent,
    MilestoneId, MilestoneSnapshot, Mission, MissionEvent, MissionId, MissionSnapshot, NumberedId,
    Role, Scope, Timestamp, Verdict,
};
use minifactory_store::layout::ref_of;
use minifactory_store::{BoardRead, Record, RecordOf, Store, Stored};
use tempfile::TempDir;

/// The actor of every write whose test is about something else than who acted.
pub const HUMAN_ACTOR: Role = Role::Human(HumanForm::Terminal);

/// A lock wait short enough to wait out in a test (DEC-0066): a store that must refuse a
/// held lock sets it, and the default of 10 s stays for the rest.
pub const SHORT_LOCK_WAIT: std::time::Duration = std::time::Duration::from_millis(300);

/// Runs git in `dir` and returns its trimmed output. Fails the test when git fails.
pub fn git(dir: &Path, args: &[&str]) -> String {
    git_with_input(dir, args, &[])
}

pub fn git_with_input(dir: &Path, args: &[&str], input: &[u8]) -> String {
    git_with_env(dir, args, input, &[])
}

/// [`git_with_input`] with more variables in the environment of the command.
pub fn git_with_env(dir: &Path, args: &[&str], input: &[u8], env: &[(&str, &str)]) -> String {
    let mut child = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        // A machine's global configuration may sign commits with a program that fails.
        .env("GIT_CONFIG_COUNT", "1")
        .env("GIT_CONFIG_KEY_0", "commit.gpgsign")
        .env("GIT_CONFIG_VALUE_0", "false")
        .envs(env.iter().copied())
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
        write_commit_at(
            &self.path,
            reference,
            parent,
            event,
            state,
            "written by a test",
        )
    }

    /// Writes one event on an entity's ref with plumbing, as a writer other than this
    /// store would: after `parent`, whose snapshot is `before`. Returns the commit.
    pub fn write_foreign<S: Stored>(
        &self,
        id: S::Id,
        parent: &str,
        before: &S,
        event: &S::Event,
    ) -> String
    where
        S::Event: Clone,
    {
        write_foreign(&self.path, id, parent, before, event)
    }

    /// Writes a whole history in the store's format, folding the records with the model,
    /// and returns the last snapshot.
    pub fn write_history<S: Stored>(&self, reference: &str, records: &[RecordOf<S>]) -> S {
        write_history_at(&self.path, reference, records)
    }
}

/// [`Repo::write_history`] in the repository at `path`.
pub fn write_history_at<S: Stored>(path: &Path, reference: &str, records: &[RecordOf<S>]) -> S {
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
        let commit = write_commit_at(
            path,
            reference,
            parent.as_deref(),
            &serde_json::to_string(record).unwrap(),
            &serde_json::to_string(&next).unwrap(),
            "written by a test",
        );
        parent = Some(commit);
        snapshot = Some(next);
    }
    snapshot.unwrap()
}

/// [`Repo::write_commit`] in the repository at `path`, with the commit message given.
pub fn write_commit_at(
    path: &Path,
    reference: &str,
    parent: Option<&str>,
    event: &str,
    state: &str,
    message: &str,
) -> String {
    let event_blob = git_with_input(path, &["hash-object", "-w", "--stdin"], event.as_bytes());
    let state_blob = git_with_input(path, &["hash-object", "-w", "--stdin"], state.as_bytes());
    let listing =
        format!("100644 blob {event_blob}\tevent.json\n100644 blob {state_blob}\tstate.json\n");
    let tree = git_with_input(path, &["mktree"], listing.as_bytes());
    let mut args = vec!["commit-tree", tree.as_str(), "-m", message];
    if let Some(parent) = parent {
        args.extend(["-p", parent]);
    }
    let commit = git(path, &args);
    git(path, &["update-ref", reference, &commit]);
    commit
}

/// Writes one event on an entity's ref in the repository at `path`, with plumbing, as a
/// writer other than the store would: after `parent`, whose snapshot is `before`. Each
/// commit's message is its own, so two such writers in the same second still write
/// different commits. Returns the commit.
pub fn write_foreign<S: Stored>(
    path: &Path,
    id: S::Id,
    parent: &str,
    before: &S,
    event: &S::Event,
) -> String
where
    S::Event: Clone,
{
    static WRITES: AtomicU64 = AtomicU64::new(0);
    let record: RecordOf<S> = Record::Event(event.clone());
    let after = before.apply(event).unwrap();
    write_commit_at(
        path,
        &ref_of(id),
        Some(parent),
        &serde_json::to_string(&record).unwrap(),
        &serde_json::to_string(&after).unwrap(),
        &format!(
            "written by another writer {}",
            WRITES.fetch_add(1, Ordering::Relaxed)
        ),
    )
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

/// A bare authority and one clone of it.
pub struct Pair {
    dir: TempDir,
    pub authority: PathBuf,
    pub clone: PathBuf,
}

impl Pair {
    pub fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let authority = dir.path().join("authority.git");
        std::fs::create_dir(&authority).unwrap();
        git(&authority, &["init", "-q", "--bare"]);
        // Every small push lands as loose objects, and receive-pack then starts a
        // detached `gc --auto` that can race the next push inside git itself. The store
        // does not run the authority's maintenance, so these tests keep it off.
        git(&authority, &["config", "gc.auto", "0"]);
        git(
            dir.path(),
            &["clone", "-q", authority.to_str().unwrap(), "clone"],
        );
        let clone = dir.path().join("clone");
        Self {
            dir,
            authority,
            clone,
        }
    }

    /// Another clone of the authority, as of now.
    pub fn second_clone(&self) -> PathBuf {
        git(
            self.dir.path(),
            &["clone", "-q", self.authority.to_str().unwrap(), "other"],
        );
        self.dir.path().join("other")
    }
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

/// The declaration of a refusal that opens a round with `items`, each as a finding.
pub fn not_valid(items: Vec<FixItem>) -> Declaration {
    Declaration::NotValid {
        fixes: items.iter().map(|item| item.id).collect(),
        findings: items
            .into_iter()
            .map(|item| Finding {
                title: item.title,
                body: item.body,
            })
            .collect(),
    }
}

pub fn fix_item(n: u32, round: u8) -> FixItem {
    FixItem::new(fix(n), mis(1), round, format!("finding {n}"))
}

pub fn decision(n: u32) -> Decision {
    Decision::new(DecisionId::new(n), "One ref per entity")
}

pub fn drive(n: u32) -> Drive {
    Drive::new(DriveId::new(n), "references", Scope::Project, Layout::Free)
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
            fixes: vec![fix(1)],
            findings: Vec::new(),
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

/// Allocates identifiers of `id`'s type until its counter has handed `id` out, so the
/// store accepts its creation.
pub fn allocated_up_to<I: NumberedId>(store: &Store, id: I) {
    while store.allocate::<I>(HUMAN_ACTOR).unwrap() < id {}
}

// Boards written through the store, the one path for flow events.

/// MIS-0001 with milestones MIL-0001 and MIL-0002, created through the store.
pub fn mission_in(store: &Store) {
    assert_eq!(store.allocate::<MissionId>(HUMAN_ACTOR).unwrap(), mis(1));
    store
        .append::<MissionSnapshot>(
            mis(1),
            None,
            &Record::Created(mission(&[1, 2])),
            HUMAN_ACTOR,
        )
        .unwrap();
    for n in [1, 2] {
        assert_eq!(store.allocate::<MilestoneId>(HUMAN_ACTOR).unwrap(), mil(n));
        store
            .append::<MilestoneSnapshot>(mil(n), None, &Record::Created(milestone(n)), HUMAN_ACTOR)
            .unwrap();
    }
}

/// Declares each step in turn, writing each group, and returns the last board read.
pub fn declare(store: &Store, declarations: Vec<Declaration>) -> BoardRead {
    let mut read = store.read_board(mis(1)).unwrap();
    for declaration in declarations {
        let group = read.board().decide(&declaration).unwrap();
        read = store.write_group(&read, &group, HUMAN_ACTOR).unwrap();
    }
    read
}

pub fn steps(n: u32) -> Vec<Declaration> {
    milestone_events(n)
        .into_iter()
        .map(Declaration::Milestone)
        .collect()
}

/// Every milestone done but the last step of MIL-0002.
pub fn before_the_last_done() -> Vec<Declaration> {
    let mut declarations = vec![Declaration::Validate];
    declarations.extend(steps(1));
    declarations.extend(steps(2));
    declarations.pop();
    declarations
}

pub fn last_done() -> Declaration {
    Declaration::Milestone(MilestoneEvent::Done {
        milestone: mil(2),
        at: at(30),
    })
}
