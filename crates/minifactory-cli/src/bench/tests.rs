//! MIS-0219 milestone 2: a bench walks from `asked` to `recommended` with a fake agent,
//! writes one research entry and one try record per option, and leaves no worktree.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::process::Command;

use minifactory_model::bench::{
    Bench, BenchEvent, BenchKind, BenchState, Candidate, Confidence, Constraint, Criterion,
    Measure, Place, Round, Weight,
};
use minifactory_model::research::{Research, ResearchKind, Source};
use minifactory_model::{BenchId, HumanForm, Role};
use minifactory_store::Record;

use super::pipeline::{Finding, Framing, Ran, Recommending, Researched, StageAgent, Tried};
use super::run_stage;
use crate::failure::Failure;
use crate::state::Store;
use crate::write::{now, writer};

const HUMAN: Role = Role::Human(HumanForm::Terminal);

fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_AUTHOR_NAME", "test")
        .env("GIT_AUTHOR_EMAIL", "test@localhost")
        .env("GIT_COMMITTER_NAME", "test")
        .env("GIT_COMMITTER_EMAIL", "test@localhost")
        .env("GIT_CONFIG_COUNT", "1")
        .env("GIT_CONFIG_KEY_0", "commit.gpgsign")
        .env("GIT_CONFIG_VALUE_0", "false")
        .status()
        .expect("git runs");
    assert!(status.success(), "git {args:?}");
}

struct Fixture {
    dir: tempfile::TempDir,
    _served: crate::support::Served,
    store: Store,
}

impl Fixture {
    fn new() -> Self {
        let dir = tempfile::tempdir().expect("tempdir");
        git(dir.path(), &["init", "-q"]);
        std::fs::write(dir.path().join("README.md"), "demo\n").expect("file");
        git(dir.path(), &["add", "."]);
        git(dir.path(), &["commit", "-q", "-m", "first"]);
        let served = crate::support::Served::start("demo");
        let store = served.connect(dir.path(), "demo");
        Self {
            dir,
            _served: served,
            store,
        }
    }

    fn ask(&self) -> BenchId {
        let id = self.store.allocate::<BenchId>(HUMAN).expect("id");
        let bench = Bench::new(
            id,
            "Pick a queue",
            BenchKind::Tech,
            Role::Steward,
            None,
            "Which queue carries the jobs?",
            now(),
        )
        .expect("bench");
        self.store
            .append::<Bench>(id, None, &Record::Created(bench), HUMAN)
            .expect("created");
        id
    }

    fn bench(&self, id: BenchId) -> Bench {
        self.store
            .read::<Bench>(id)
            .expect("read")
            .expect("exists")
            .snapshot
    }

    /// The human answers in the workshop.
    fn answer(&self, id: BenchId) {
        let head = self
            .store
            .read::<Bench>(id)
            .expect("read")
            .expect("it")
            .head;
        let event = BenchEvent::Feedback {
            bench: id,
            round: Round {
                by: HUMAN,
                place: Place::Feedback,
                said: "Fine, go on.".to_owned(),
                changed: String::new(),
                at: now(),
            },
        };
        self.store
            .append::<Bench>(id, Some(head), &Record::Event(event), HUMAN)
            .expect("feedback");
    }

    fn run(&self, id: BenchId, agent: &dyn StageAgent) -> Result<Ran, Failure> {
        let writer = writer(&self.store).expect("lock");
        run_stage(&writer, id, agent, Role::Steward)
    }

    fn worktrees(&self) -> usize {
        let output = Command::new("git")
            .args(["worktree", "list", "--porcelain"])
            .current_dir(self.dir.path())
            .output()
            .expect("git runs");
        String::from_utf8_lossy(&output.stdout)
            .lines()
            .filter(|line| line.starts_with("worktree "))
            .count()
    }

    fn left_in_folder(&self) -> usize {
        let folder = self.store.common_dir().join("minifactory-bench");
        std::fs::read_dir(folder).map_or(0, Iterator::count)
    }
}

/// An agent that answers from a script and records where it tried.
struct Fake {
    candidates: Vec<Candidate>,
    tried_in: RefCell<Vec<PathBuf>>,
    fail_try_of: Option<&'static str>,
}

impl Fake {
    fn two() -> Self {
        Self {
            candidates: ["alpha", "beta"]
                .map(|name| Candidate {
                    name: name.to_owned(),
                    dropped: None,
                })
                .to_vec(),
            tried_in: RefCell::new(Vec::new()),
            fail_try_of: None,
        }
    }
}

impl StageAgent for Fake {
    fn frame(&self, _bench: &Bench) -> Result<Framing, Failure> {
        Ok(Framing {
            constraints: vec![Constraint {
                text: "no GPL dependency".to_owned(),
                from: None,
            }],
            criteria: vec![Criterion {
                name: "throughput".to_owned(),
                weight: Weight::Must,
            }],
            script: Some("./measure.sh".to_owned()),
        })
    }

    fn research(&self, _bench: &Bench) -> Result<Researched, Failure> {
        Ok(Researched {
            candidates: self.candidates.clone(),
            findings: self
                .candidates
                .iter()
                .map(|candidate| Finding {
                    title: format!("About {}", candidate.name),
                    finding: format!("{} is a queue.", candidate.name),
                    kind: ResearchKind::Survey,
                    sources: vec![Source::Web {
                        url: format!("https://example.org/{}", candidate.name),
                    }],
                })
                .collect(),
        })
    }

    fn try_option(&self, _bench: &Bench, option: &str, worktree: &Path) -> Result<Tried, Failure> {
        assert!(
            worktree.join("README.md").exists(),
            "a checkout of the repository"
        );
        std::fs::write(worktree.join("sketch.rs"), "fn main() {}\n").expect("sketch");
        self.tried_in.borrow_mut().push(worktree.to_path_buf());
        if self.fail_try_of == Some(option) {
            return Err(Failure::new("the try failed", "the script exited 1", None));
        }
        Ok(Tried {
            measures: vec![Measure {
                name: "jobs per second".to_owned(),
                value: "2000".to_owned(),
            }],
            summary: format!("{option} done in 40 lines."),
        })
    }

    fn recommend(&self, _bench: &Bench) -> Result<Recommending, Failure> {
        Ok(Recommending {
            option: "alpha".to_owned(),
            confidence: Confidence::Medium,
            evidence: "It measured best on the common task.".to_owned(),
        })
    }
}

#[test]
fn a_bench_walks_from_asked_to_recommended_and_leaves_no_worktree() {
    let fixture = Fixture::new();
    let id = fixture.ask();
    let agent = Fake::two();
    assert_eq!(fixture.bench(id).state, BenchState::Asked);

    // frame, research, then one try per option; the last try opens the workshop.
    for _ in 0..4 {
        assert!(matches!(fixture.run(id, &agent).unwrap(), Ran::Done { .. }));
    }
    let bench = fixture.bench(id);
    assert_eq!(bench.state, BenchState::Workshop);
    assert_eq!(bench.script.as_deref(), Some("./measure.sh"));

    // The workshop waits on the human, then recommends once they answered.
    assert!(matches!(
        fixture.run(id, &agent).unwrap(),
        Ran::Waiting {
            state: BenchState::Workshop,
            ..
        }
    ));
    fixture.answer(id);
    assert!(matches!(fixture.run(id, &agent).unwrap(), Ran::Done { .. }));
    assert_eq!(fixture.bench(id).state, BenchState::Recommended);
    assert!(matches!(
        fixture.run(id, &agent).unwrap(),
        Ran::Waiting {
            state: BenchState::Recommended,
            ..
        }
    ));

    let bench = fixture.bench(id);
    assert_eq!(bench.options.len(), 2);
    assert!(bench.options.iter().all(|option| option.tried.is_some()));
    assert_eq!(bench.research.len(), 2);
    let entries = fixture.store.read_all::<Research>().unwrap();
    assert_eq!(entries.len(), 2);
    assert!(entries.iter().all(|entry| {
        entry
            .snapshot
            .feeds
            .contains(&minifactory_model::EntityId::Bench(id))
    }));

    // Each option was tried in a worktree of its own, and none is left.
    let tried = agent.tried_in.borrow();
    assert_eq!(tried.len(), 2);
    assert_ne!(tried[0], tried[1]);
    assert!(tried.iter().all(|path| !path.exists()));
    assert_eq!(fixture.worktrees(), 1);
    assert_eq!(fixture.left_in_folder(), 0);
}

#[test]
fn a_dropped_candidate_is_kept_with_its_reason_and_never_tried() {
    let fixture = Fixture::new();
    let id = fixture.ask();
    let mut agent = Fake::two();
    agent.candidates[1].dropped = Some("breaks the licence rule".to_owned());
    for _ in 0..3 {
        fixture.run(id, &agent).unwrap();
    }
    let bench = fixture.bench(id);
    assert_eq!(bench.state, BenchState::Workshop);
    assert_eq!(agent.tried_in.borrow().len(), 1);
    assert_eq!(
        bench.options[1].dropped.as_deref(),
        Some("breaks the licence rule")
    );
}

#[test]
fn a_try_that_fails_writes_nothing_and_leaves_no_worktree() {
    let fixture = Fixture::new();
    let id = fixture.ask();
    let mut agent = Fake::two();
    agent.fail_try_of = Some("alpha");
    fixture.run(id, &agent).unwrap();
    fixture.run(id, &agent).unwrap();
    let failure = fixture.run(id, &agent).unwrap_err();
    assert!(
        failure.to_string().contains("the script exited 1"),
        "{failure}"
    );
    assert!(
        fixture
            .bench(id)
            .options
            .iter()
            .all(|option| option.tried.is_none())
    );
    assert_eq!(fixture.worktrees(), 1);
    assert_eq!(fixture.left_in_folder(), 0);
}

#[test]
fn an_agent_that_leaves_no_survivor_burns_no_research_number() {
    let fixture = Fixture::new();
    let id = fixture.ask();
    let mut agent = Fake::two();
    agent.candidates[0].dropped = Some("too slow".to_owned());
    agent.candidates[1].dropped = Some("breaks the licence rule".to_owned());
    fixture.run(id, &agent).unwrap();
    assert!(fixture.run(id, &agent).is_err());
    assert!(fixture.store.read_all::<Research>().unwrap().is_empty());
    assert_eq!(fixture.bench(id).state, BenchState::Researching);
}

#[test]
fn a_dropped_bench_is_over() {
    let fixture = Fixture::new();
    let id = fixture.ask();
    let head = fixture.store.read::<Bench>(id).unwrap().unwrap().head;
    let event = BenchEvent::Dropped {
        bench: id,
        reason: "no longer needed".to_owned(),
        at: now(),
    };
    fixture
        .store
        .append::<Bench>(id, Some(head), &Record::Event(event), HUMAN)
        .unwrap();
    assert_eq!(
        fixture.run(id, &Fake::two()).unwrap(),
        Ran::Over {
            state: BenchState::Dropped
        }
    );
}

#[test]
fn a_worktree_left_by_a_killed_try_does_not_block_the_next() {
    let fixture = Fixture::new();
    let id = fixture.ask();
    let left = fixture
        .store
        .common_dir()
        .join("minifactory-bench")
        .join(format!("{id}-0"));
    let root = fixture.store.main_root().unwrap();
    git(
        &root,
        &["worktree", "add", "--detach", left.to_str().unwrap()],
    );
    let agent = Fake::two();
    for _ in 0..3 {
        fixture.run(id, &agent).unwrap();
    }
    assert_eq!(agent.tried_in.borrow().len(), 1);
    assert_eq!(fixture.worktrees(), 1);
}

#[test]
fn a_candidate_twice_burns_no_research_number() {
    let fixture = Fixture::new();
    let id = fixture.ask();
    let mut agent = Fake::two();
    agent.candidates[1].name = "alpha".to_owned();
    fixture.run(id, &agent).unwrap();
    assert!(fixture.run(id, &agent).is_err());
    assert!(fixture.store.read_all::<Research>().unwrap().is_empty());
}

#[test]
fn a_second_opening_of_the_workshop_waits_for_a_new_answer() {
    let fixture = Fixture::new();
    let id = fixture.ask();
    let agent = Fake::two();
    for _ in 0..4 {
        fixture.run(id, &agent).unwrap();
    }
    fixture.answer(id);
    let head = fixture.store.read::<Bench>(id).unwrap().unwrap().head;
    fixture
        .store
        .append::<Bench>(
            id,
            Some(head),
            &Record::Event(BenchEvent::Retried {
                bench: id,
                at: now(),
            }),
            HUMAN,
        )
        .unwrap();
    for _ in 0..2 {
        fixture.run(id, &agent).unwrap();
    }
    assert_eq!(fixture.bench(id).state, BenchState::Workshop);
    assert!(matches!(
        fixture.run(id, &agent).unwrap(),
        Ran::Waiting { .. }
    ));
}
