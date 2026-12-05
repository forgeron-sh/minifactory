//! Helpers shared by the CLI's tests. Entities are written through the store, as the
//! commands of MIS-0007 will; what the binary prints is checked from the outside.

use std::collections::HashMap;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::process::Command as Process;
use std::sync::{LazyLock, Mutex};
use std::thread;
use std::time::Duration;

use assert_cmd::Command;
use minifactory_cli::state::Store;
use minifactory_model::{
    Authorizes, Decision, DecisionEvent, DecisionId, Declaration, Delivery, DeliveryEvent,
    DeliveryId, Finding, FixEvent, FixId, FixItem, HumanForm, MilestoneEvent, MilestoneId,
    MilestoneSnapshot, Mission, MissionId, MissionSnapshot, Origin, Role, Timestamp,
};
use minifactory_protocol::TokenKind;
use minifactory_store::Record;
use serde_json::Value;
use tempfile::TempDir;

use crate::support::Served;

/// The actor of every write whose test is about something else than who acted.
pub const HUMAN_ACTOR: Role = Role::Human(HumanForm::Terminal);

/// Runs git in `dir` and returns its trimmed output. Fails the test when git fails.
pub fn git(dir: &Path, args: &[&str]) -> String {
    git_with_env(dir, args, &[])
}

/// [`git`] with more variables in the environment of the command.
pub fn git_with_env(dir: &Path, args: &[&str], env: &[(&str, &str)]) -> String {
    let output = Process::new("git")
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
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

/// The variable that lets `run --launch` start by hand (DEC-0053): it holds the process
/// id of the caller, which only `run` and `orchestrate` set.
pub const LAUNCHED_BY: &str = "MINIFACTORY_LAUNCHED_BY";

/// The value of [`LAUNCHED_BY`] for a binary this test process starts itself: its own
/// process id, the binary's parent. The one place a test launches by hand.
pub fn launched_by_tests() -> String {
    std::process::id().to_string()
}

/// The binary, run in `dir` as the human: no role marker and no session is inherited
/// from the session that runs the tests. It is launched by the test process, so a hand
/// `run --launch` is accepted; a test of the refusal sets or removes [`LAUNCHED_BY`].
pub fn minifactory(dir: &Path) -> Command {
    let mut command = Command::cargo_bin("minifactory").unwrap();
    if let Some(token) = token_of(dir) {
        command.env("MINIFACTORY_TOKEN", token);
    }
    command
        .current_dir(dir)
        .env_remove("MINIFACTORY_ROLE")
        .env_remove("MINIFACTORY_SESSION")
        .env(LAUNCHED_BY, launched_by_tests());
    command
}

/// The human token of each test server, by its address: a repository records the address
/// of its project in its git config, and a command run anywhere in it (a mission's
/// worktree too) is given the token of that server, as an agent session is.
static TOKENS: LazyLock<Mutex<HashMap<String, String>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

/// Makes `token` the one `minifactory(dir)` gives to commands run in a repository of the
/// server at `url`.
pub fn remember_token(url: &str, token: &str) {
    TOKENS
        .lock()
        .unwrap()
        .insert(url.to_owned(), token.to_owned());
}

/// The project address recorded for the repository that holds `dir`.
fn recorded_server(dir: &Path) -> Option<String> {
    let output = Process::new("git")
        .arg("-C")
        .arg(dir)
        .args(["config", "--get", "minifactory.server"])
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

/// The token of the server the repository holding `dir` is a project of.
pub fn token_of(dir: &Path) -> Option<String> {
    let address = recorded_server(dir)?;
    let (server, _) = address.rsplit_once("/p/")?;
    TOKENS.lock().unwrap().get(server).cloned()
}

/// The store of the repository holding `dir`, connected to its project's server.
pub fn open(dir: &Path) -> Store {
    let store = Store::open(dir).unwrap();
    let address = recorded_server(dir).expect("a repository of a test server");
    let (server, project) = address.rsplit_once("/p/").unwrap();
    let token = TOKENS.lock().unwrap().get(server).cloned().unwrap();
    let client = minifactory_cli::client::Client::new(server, project, &token).unwrap();
    store.with_client(client)
}

/// What one run printed.
pub struct Run {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

impl Run {
    /// The one JSON value printed on stdout.
    pub fn json(&self) -> Value {
        serde_json::from_str(&self.stdout)
            .unwrap_or_else(|err| panic!("not one JSON value ({err}): {}", self.stdout))
    }

    /// The JSON values of `list --json`: one object on each line of stdout, none for an
    /// empty list.
    pub fn json_lines(&self) -> Vec<Value> {
        self.stdout
            .lines()
            .map(|line| {
                serde_json::from_str(line)
                    .unwrap_or_else(|err| panic!("not one JSON value per line ({err}): {line}"))
            })
            .collect()
    }

    /// Asserts the command line was refused as a usage error: exit code 2 and one line on
    /// stderr, without a panic (DEC-0041).
    pub fn assert_usage_error(&self) -> &str {
        assert_eq!(
            self.code, 2,
            "stdout: {}\nstderr: {}",
            self.stdout, self.stderr
        );
        assert!(!self.stderr.contains("panicked"), "{}", self.stderr);
        assert_eq!(
            self.stderr.trim_end().lines().count(),
            1,
            "one line expected: {:?}",
            self.stderr
        );
        self.stderr.trim_end()
    }

    /// Asserts the run failed with exit code 1 and one line on stderr, without a panic.
    #[track_caller]
    pub fn assert_one_line_error(&self) -> &str {
        self.assert_one_line_with_code(1)
    }

    /// Asserts the run was refused: exit code 3 and one line on stderr (DEC-0041).
    #[track_caller]
    pub fn assert_one_line_refusal(&self) -> &str {
        self.assert_one_line_with_code(3)
    }

    #[track_caller]
    pub fn assert_one_line_with_code(&self, code: i32) -> &str {
        assert_eq!(
            self.code, code,
            "stdout: {}\nstderr: {}",
            self.stdout, self.stderr
        );
        assert!(!self.stderr.contains("panicked"), "{}", self.stderr);
        assert_eq!(
            self.stderr.trim_end().lines().count(),
            1,
            "one line expected: {:?}",
            self.stderr
        );
        self.stderr.trim_end()
    }
}

impl Run {}

pub fn run(dir: &Path, args: &[&str]) -> Run {
    let output = minifactory(dir).args(args).output().unwrap();
    Run {
        code: output.status.code().unwrap_or(-1),
        stdout: String::from_utf8(output.stdout).unwrap(),
        stderr: String::from_utf8(output.stderr).unwrap(),
    }
}

/// The project every test repository is a project of.
pub const PROJECT: &str = "demo";

/// A git repository in a temporary directory, removed with the value, and the project
/// server it is a project of, started in this process.
pub struct Repo {
    dir: TempDir,
    pub path: PathBuf,
    pub served: Served,
    /// A human's token for the project.
    pub token: String,
}

impl Repo {
    pub fn new() -> Self {
        Self::made(false, true)
    }

    /// A repository that is not a project of the server: nothing is recorded in it.
    pub fn unconnected() -> Self {
        Self::made(false, false)
    }

    /// A bare repository, a project of the server.
    pub fn bare() -> Self {
        Self::made(true, true)
    }

    fn made(bare: bool, connected: bool) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("repo");
        std::fs::create_dir(&path).unwrap();
        if bare {
            git(&path, &["init", "-q", "--bare"]);
        } else {
            git(&path, &["init", "-q"]);
        }
        let served = Served::start(PROJECT);
        let token = served.token(TokenKind::Human, PROJECT);
        TOKENS
            .lock()
            .unwrap()
            .insert(served.url.clone(), token.clone());
        if connected {
            git(
                &path,
                &[
                    "config",
                    "minifactory.server",
                    &format!("{}/p/{PROJECT}", served.url),
                ],
            );
        }
        Self {
            dir,
            path,
            served,
            token,
        }
    }

    /// The address of this repository's server, without a project.
    pub fn server_url(&self) -> String {
        self.served.url.clone()
    }

    /// The secret of a runner token for this repository's project.
    pub fn runner_token(&self) -> String {
        self.served.token(TokenKind::Runner, PROJECT)
    }

    /// A directory outside any repository, next to this one.
    pub fn outside(&self) -> PathBuf {
        let path = self.dir.path().join("outside");
        std::fs::create_dir_all(&path).unwrap();
        path
    }

    pub fn store(&self) -> Store {
        open(&self.path)
    }

    pub fn run(&self, args: &[&str]) -> Run {
        run(&self.path, args)
    }

    pub fn git(&self, args: &[&str]) -> String {
        git(&self.path, args)
    }
}

impl Drop for Repo {
    /// The state is on the server (DEC-0109): a command that leaves a ref of the old
    /// store behind is a regression.
    fn drop(&mut self) {
        if !thread::panicking() {
            assert_eq!(git_refs(&self.path), Vec::<String>::new());
        }
    }
}

/// Every entity of the project the repository at `path` records, as the line the refs of
/// the old store gave (`entity/<kind>/<ID> <sequence>`): a probe of what a
/// command wrote. The state is on the server now: git holds no ref of the old store,
/// which `git_refs` reports.
pub fn refs(path: &Path) -> Vec<String> {
    use minifactory_model::NumberedId;
    fn of<I: NumberedId>(store: &Store, out: &mut Vec<String>) {
        let client = store.client().unwrap();
        for id in client.list::<I>().unwrap() {
            let head = client.head(id).unwrap().map_or(0, |head| head.sequence());
            out.push(format!(
                "entity/{}/{id} {head}",
                id.to_string().split('-').next().unwrap().to_lowercase()
            ));
        }
    }
    let store = open(path);
    let mut out = Vec::new();
    of::<minifactory_model::MissionId>(&store, &mut out);
    of::<minifactory_model::MilestoneId>(&store, &mut out);
    of::<minifactory_model::FixId>(&store, &mut out);
    of::<minifactory_model::DecisionId>(&store, &mut out);
    of::<minifactory_model::DriveId>(&store, &mut out);
    of::<minifactory_model::SessionId>(&store, &mut out);
    of::<minifactory_model::QuestionId>(&store, &mut out);
    of::<minifactory_model::DeliveryId>(&store, &mut out);
    of::<minifactory_model::DebtId>(&store, &mut out);
    of::<minifactory_model::DefectId>(&store, &mut out);
    of::<minifactory_model::RiskId>(&store, &mut out);
    of::<minifactory_model::TrapId>(&store, &mut out);
    of::<minifactory_model::NoteId>(&store, &mut out);
    of::<minifactory_model::AlertId>(&store, &mut out);
    out.push(format!(
        "sync {}",
        store.client().unwrap().sync_id().unwrap()
    ));
    out
}

/// Every ref of the old store in the repository at `path`: none, since DEC-0109.
pub fn git_refs(path: &Path) -> Vec<String> {
    git(
        path,
        &[
            "for-each-ref",
            "--format=%(refname) %(objectname)",
            concat!("refs/", "minifactory/"),
        ],
    )
    .lines()
    .map(str::to_owned)
    .collect()
}

pub const BODY: &str = "## Objective\n\nShow what waits on the human.\n\n- [ ] inbox\n";

pub fn at(seconds: u64) -> Timestamp {
    Timestamp::from_unix_seconds(seconds)
}

/// Commit times are in seconds: waiting past one keeps two writes apart in age.
pub fn next_second() {
    thread::sleep(Duration::from_millis(1100));
}

/// A proposed decision, with its body.
pub fn decision(store: &Store, title: &str) -> DecisionId {
    let id = store.allocate::<DecisionId>(HUMAN_ACTOR).unwrap();
    store
        .append::<Decision>(
            id,
            None,
            &Record::Created(Decision::new(id, title).with_body(BODY)),
            HUMAN_ACTOR,
        )
        .unwrap();
    id
}

/// A decision moved by one event.
pub fn decide(store: &Store, id: DecisionId, event: DecisionEvent) {
    let head = store.head(id).unwrap();
    store
        .append::<Decision>(id, head, &Record::Event(event), HUMAN_ACTOR)
        .unwrap();
}

/// A draft mission with `milestones` milestones, each with its body.
pub fn mission(store: &Store, title: &str, milestones: u32) -> (MissionId, Vec<MilestoneId>) {
    mission_of(store, title, milestones, None)
}

/// [`mission`] naming `initiative`, which the store does not check (DEC-0006).
pub fn mission_of(
    store: &Store,
    title: &str,
    milestones: u32,
    initiative: Option<DeliveryId>,
) -> (MissionId, Vec<MilestoneId>) {
    let id = store.allocate::<MissionId>(HUMAN_ACTOR).unwrap();
    let ids: Vec<MilestoneId> = (0..milestones)
        .map(|_| store.allocate::<MilestoneId>(HUMAN_ACTOR).unwrap())
        .collect();
    let mut definition = Mission::new(id, title).with_body(BODY);
    definition.initiative = initiative;
    definition.milestones.clone_from(&ids);
    store
        .append::<MissionSnapshot>(id, None, &Record::Created(definition), HUMAN_ACTOR)
        .unwrap();
    for (index, milestone) in ids.iter().enumerate() {
        let position = NonZeroU32::new(u32::try_from(index).unwrap() + 1).unwrap();
        store
            .append::<MilestoneSnapshot>(
                *milestone,
                None,
                &Record::Created(
                    minifactory_model::Milestone::new(
                        *milestone,
                        id,
                        position,
                        format!("milestone {}", index + 1),
                    )
                    .with_body(BODY),
                ),
                HUMAN_ACTOR,
            )
            .unwrap();
    }
    (id, ids)
}

/// Declares each step in turn on the mission's board, writing each group.
pub fn declare(store: &Store, mission: MissionId, declarations: Vec<Declaration>) {
    for declaration in declarations {
        let read = store.read_board(mission).unwrap();
        let group = read.board().decide(&declaration).unwrap();
        store.write_group(&read, &group, HUMAN_ACTOR).unwrap();
    }
}

/// Every step of a milestone.
pub fn steps(milestone: MilestoneId) -> Vec<Declaration> {
    vec![
        Declaration::Milestone(MilestoneEvent::Started { milestone }),
        Declaration::Milestone(MilestoneEvent::TestsWritten {
            milestone,
            tests: "aa".parse().unwrap(),
        }),
        Declaration::Milestone(MilestoneEvent::ImplementationDone {
            milestone,
            tree: "bb".parse().unwrap(),
        }),
        Declaration::Milestone(MilestoneEvent::Done {
            milestone,
            at: at(10),
        }),
    ]
}

/// Validates a mission and runs its milestones to review.
pub fn to_review(store: &Store, mission: MissionId, milestones: &[MilestoneId]) {
    let mut declarations = vec![Declaration::Validate];
    for milestone in milestones {
        declarations.extend(steps(*milestone));
    }
    declare(store, mission, declarations);
}

/// A refusal that opens a round with `items`, or none after the last round.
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

/// A `not valid` verdict with one finding, then the finding fixed: back to review.
pub fn round(store: &Store, mission: MissionId, round: u8) -> FixId {
    let item = store.allocate::<FixId>(HUMAN_ACTOR).unwrap();
    let finding =
        FixItem::new(item, mission, round, format!("finding of round {round}")).with_body(BODY);
    declare(
        store,
        mission,
        vec![
            not_valid(vec![finding]),
            Declaration::Fix(FixEvent::Started { item }),
            Declaration::Fix(FixEvent::Done { item, at: at(20) }),
        ],
    );
    item
}

/// A mission refused after its last round of fix: in problem.
pub fn in_problem(store: &Store, title: &str) -> MissionId {
    let (id, milestones) = mission(store, title, 1);
    to_review(store, id, &milestones);
    for n in 1..=minifactory_model::MAX_FIX_ROUNDS {
        round(store, id, n);
    }
    declare(store, id, vec![not_valid(Vec::new())]);
    id
}

/// What a repository holds that a read must leave alone: every ref with its target,
/// every file under the git directory but the index (git may refresh its stat data), the
/// config, and the working tree's status.
pub fn state_of(path: &Path) -> Vec<String> {
    let mut state = vec![git(
        path,
        &["for-each-ref", "--format=%(refname) %(objectname)"],
    )];
    let mut files = Vec::new();
    collect(&path.join(".git"), &mut files);
    files.sort();
    state.extend(files);
    // The state is on the server: what a command wrote shows in its entities.
    state.extend(refs(path));
    state.push(git(
        path,
        &["status", "--porcelain", "--untracked-files=all"],
    ));
    state
}

fn collect(dir: &Path, files: &mut Vec<String>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        if path.is_dir() {
            collect(&path, files);
        } else if path.file_name().is_some_and(|name| name != "index") {
            let bytes = std::fs::read(&path).unwrap();
            files.push(format!("{} {}", path.display(), bytes.len()));
            if path.file_name().is_some_and(|name| name == "config") {
                files.push(String::from_utf8_lossy(&bytes).into_owned());
            }
        }
    }
}

// MIS-0007: the write commands.

/// The binary with `MINIFACTORY_ROLE` set, as in an agent session launched for a role.
pub fn run_as(dir: &Path, role: &str, args: &[&str]) -> Run {
    let output = minifactory(dir)
        .env("MINIFACTORY_ROLE", role)
        .args(args)
        .output()
        .unwrap();
    Run {
        code: output.status.code().unwrap_or(-1),
        stdout: String::from_utf8(output.stdout).unwrap(),
        stderr: String::from_utf8(output.stderr).unwrap(),
    }
}

/// A line that tells the human what to do next after a command (MIS-0056): a human gate
/// that sent nothing to the authority, `init` with the checks file untracked or the rules
/// file written, `agents` with the file uncommitted. It is no part of what a write prints.
fn is_note(line: &str) -> bool {
    line.starts_with("next ")
        || line.starts_with("unsent ")
        || (line.starts_with("note ") && !line.starts_with("note NTE-"))
        // What `init` says of the rules file, and nothing else that starts with the word.
        || line == "rules written .minifactory/rules.toml"
        || line == "rules kept .minifactory/rules.toml"
}

#[test]
fn only_the_two_init_lines_about_the_rules_file_are_notes() {
    assert!(is_note("rules written .minifactory/rules.toml"));
    assert!(is_note("rules kept .minifactory/rules.toml"));
    for line in [
        "rules none",
        "rules other",
        "rules written elsewhere.toml",
        "rules written .minifactory/rules.toml now",
    ] {
        assert!(!is_note(line), "{line}");
    }
}

/// Asserts a write succeeded and printed one line, or one JSON value with `--json`. The
/// notes of [`is_note`] are not counted.
pub fn assert_one_line(run: &Run, args: &[&str]) {
    assert_eq!(run.code, 0, "{args:?}: {}\n{}", run.stderr, run.stdout);
    // `init` also says what it did with the project drive (MIS-0090): the line is
    // `drive create`'s own, which is not a note there.
    let init = args.first() == Some(&"init");
    assert_eq!(
        run.stdout
            .trim_end()
            .lines()
            .filter(|line| !(is_note(line) || init && line.starts_with("drive ")))
            .count(),
        1,
        "{args:?} printed more than one line: {}",
        run.stdout
    );
    if args.contains(&"--json") {
        run.json();
    }
}

/// A write run as the human, which must succeed with one line.
pub fn step(dir: &Path, args: &[&str]) -> Run {
    let run = run(dir, args);
    assert_one_line(&run, args);
    run
}

/// A write run as an agent of `role`, which must succeed with one line.
pub fn step_as(dir: &Path, role: &str, args: &[&str]) -> Run {
    let run = run_as(dir, role, args);
    assert_one_line(&run, args);
    run
}

/// A plan with two milestones, deciding `decided`.
pub fn plan_text(title: &str, decided: &[&str]) -> String {
    let decided: Vec<String> = decided.iter().map(|id| format!("{id:?}")).collect();
    format!(
        r#"title = "{title}"
body = """
## Objective

{title}, through the binary.
"""
decided = [{}]
difficulty = "medium"
model = "sonnet"

[[milestones]]
position = 1
title = "First"
body = "The first milestone."

[[milestones]]
position = 2
title = "Second"
body = "The second milestone."
"#,
        decided.join(", ")
    )
}

/// Writes `text` to a plan file outside the repository and returns its path as text.
pub fn plan_file(dir: &Path, name: &str, text: &str) -> String {
    let path = dir.join(format!("{name}.toml"));
    std::fs::write(&path, text).unwrap();
    path.to_str().unwrap().to_owned()
}

/// MIS-0001 created from a two-milestone plan and made ready by the human, in `dir`.
pub fn ready_mission(dir: &Path) {
    ready_mission_from(dir, &plan_text("Ready", &[]));
}

/// [`ready_mission`] from the plan `text`.
pub fn ready_mission_from(dir: &Path, text: &str) {
    let outside = dir.parent().unwrap();
    let plan = plan_file(outside, "ready-plan", text);
    step(dir, &["mission", "new", "--from", &plan]);
    step(dir, &["mission", "ready", "MIS-0001"]);
}

/// Writes a file of the working tree at `dir`.
pub fn write_file(dir: &Path, path: &str, text: &str) {
    let path = dir.join(path);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// The content hash of `files`, as git's own binary computes it: the blob id of a
/// manifest listing each file's path from the root, a NUL, and its blob id.
pub fn expected_hash(dir: &Path, files: &[&str]) -> String {
    let mut sorted = files.to_vec();
    sorted.sort_unstable();
    let manifest: String = sorted
        .iter()
        .map(|file| format!("{file}\0{}\n", git(dir, &["hash-object", "--", file])))
        .collect();
    let mut child = Process::new("git")
        .arg("-C")
        .arg(dir)
        .args(["hash-object", "--stdin"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    std::io::Write::write_all(&mut child.stdin.take().unwrap(), manifest.as_bytes()).unwrap();
    let output = child.wait_with_output().unwrap();
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

/// Commits the test files under `tests` of the working tree at `dir`: `tests-written`
/// hashes only what is committed (DEC-0053). Nothing new to commit is no failure.
pub fn commit_tests(dir: &Path) {
    git(dir, &["add", "tests"]);
    git(dir, &["commit", "-q", "--allow-empty", "-m", "tests"]);
}

/// Every step of a milestone, run by the coder, with `tests` as its test files.
pub fn run_milestone(dir: &Path, milestone: &str, tests: &str) {
    step_as(dir, "coder", &["milestone", "start", milestone]);
    commit_tests(dir);
    step_as(
        dir,
        "coder",
        &["milestone", "tests-written", milestone, "--files", tests],
    );
    step_as(
        dir,
        "coder",
        &[
            "milestone",
            "implementation-done",
            milestone,
            "--files",
            ".",
        ],
    );
    step_as(dir, "coder", &["milestone", "done", milestone]);
}

/// MIS-0001 of [`ready_mission`], with both milestones run by the coder: in review.
pub fn in_review(dir: &Path) {
    ready_mission(dir);
    write_file(dir, "tests/a.rs", "#[test] fn a() {}\n");
    run_milestone(dir, "MIL-0001", "tests");
    run_milestone(dir, "MIL-0002", "tests");
}

/// The fixer handles each item, in turn.
pub fn fix_all(dir: &Path, items: &[&str]) {
    for item in items {
        step_as(dir, "fixer", &["fix", "start", item]);
        step_as(dir, "fixer", &["fix", "done", item]);
    }
}

/// The `actor` of each record `log <id> --json` prints, oldest first.
pub fn actors(dir: &Path, id: &str) -> Vec<String> {
    run(dir, &["log", id, "--json"])
        .json()
        .as_array()
        .unwrap()
        .iter()
        .map(|event| event["actor"].as_str().unwrap_or("null").to_owned())
        .collect()
}

/// Asserts every record of `id` after the first `skip` is written by `actor`.
pub fn assert_actor_after(dir: &Path, id: &str, skip: usize, actor: &str) {
    let found = actors(dir, id);
    assert!(found.len() > skip, "{id}: {found:?}");
    assert!(
        found[skip..].iter().all(|found| found == actor),
        "{id}: {found:?}, expected {actor} after the first {skip}"
    );
}

/// The binary as `form` (`human`, `plain` or `json`, through the test hook), without colour.
pub fn run_form(dir: &Path, form: &str, args: &[&str]) -> Run {
    run_form_env(dir, form, &[("NO_COLOR", "1")], args)
}

/// [`run_form`] with colour allowed: `NO_COLOR` is not set.
pub fn run_form_colour(dir: &Path, form: &str, args: &[&str]) -> Run {
    run_form_env(dir, form, &[], args)
}

fn run_form_env(dir: &Path, form: &str, env: &[(&str, &str)], args: &[&str]) -> Run {
    let mut command = minifactory(dir);
    command.env("MINIFACTORY_FORM", form).env_remove("NO_COLOR");
    command.env_remove("TERM");
    for (key, value) in env {
        command.env(key, value);
    }
    let output = command.args(args).output().unwrap();
    Run {
        code: output.status.code().unwrap_or(-1),
        stdout: String::from_utf8(output.stdout).unwrap(),
        stderr: String::from_utf8(output.stderr).unwrap(),
    }
}

/// A delivery written through the store and moved to `status` by the events its life
/// cycle allows (DEC-0063), the plan decision included: what `initiative new` and its
/// gates did before the commands of MIS-0238.
pub fn delivery_at(store: &Store, status: &str) -> DeliveryId {
    let id = store.allocate::<DeliveryId>(HUMAN_ACTOR).unwrap();
    store
        .append::<Delivery>(
            id,
            None,
            &Record::Created(
                Delivery::new(id, "A delivery", "A goal.", Origin::Human, None).unwrap(),
            ),
            HUMAN_ACTOR,
        )
        .unwrap();
    let step = |event: DeliveryEvent| {
        let head = store.head(id).unwrap();
        store
            .append::<Delivery>(id, head, &Record::Event(event), HUMAN_ACTOR)
            .unwrap();
    };
    let steps: &[&str] = match status {
        "draft" => &[],
        "planned" => &["plan"],
        "active" => &["plan", "start"],
        "review" => &["plan", "start", "review"],
        "done" => &["plan", "start", "review", "done"],
        "abandoned" => &["abandon"],
        other => panic!("no such delivery state: {other}"),
    };
    for named in steps {
        match *named {
            "plan" => {
                let plan = store.allocate::<DecisionId>(HUMAN_ACTOR).unwrap();
                store
                    .append::<Decision>(
                        plan,
                        None,
                        &Record::Created(
                            Decision::new(plan, "Plan")
                                .with_body(BODY)
                                .authorizing(Authorizes::Delivery(id)),
                        ),
                        HUMAN_ACTOR,
                    )
                    .unwrap();
                decide(store, plan, DecisionEvent::Accepted { decision: plan });
            }
            "start" => step(DeliveryEvent::Activated { delivery: id }),
            "review" => step(DeliveryEvent::ReviewRequested { delivery: id }),
            "done" => step(DeliveryEvent::Done { delivery: id }),
            _ => step(DeliveryEvent::Abandoned { delivery: id }),
        }
    }
    id
}

/// A repository with DLV-0001 and DLV-0002 active, DLV-0003 draft, DLV-0004 done and
/// DLV-0005 abandoned. The missions are created from plans (MIS-0083): MIS-0001 names
/// DLV-0001, MIS-0002 names DLV-0002, MIS-0003 names none and MIS-0004 names DLV-0003.
pub fn with_deliveries() -> Repo {
    let repo = Repo::new();
    crate::drive::code_commit(&repo);
    step(&repo.path, &["init"]);
    let store = repo.store();
    for status in ["active", "active", "draft", "done", "abandoned"] {
        delivery_at(&store, status);
    }
    for (title, delivery) in [
        ("First", Some("DLV-0001")),
        ("Second", Some("DLV-0002")),
        ("Third", None),
        ("Fourth", Some("DLV-0003")),
    ] {
        let mut text = plan_text(title, &[]);
        if let Some(delivery) = delivery {
            text = text.replacen(
                "model = \"sonnet\"\n",
                &format!("model = \"sonnet\"\ninitiative = \"{delivery}\"\n"),
                1,
            );
        }
        let plan = plan_file(&repo.outside(), "plan", &text);
        step(&repo.path, &["mission", "new", "--from", &plan]);
    }
    repo
}

/// The deadline of a wait on the whole of a `run`, or of any command that ends by itself.
pub const WAIT: Duration = Duration::from_secs(60);

/// Waits for `child` to end and returns its output, as `wait_with_output` does, but gives up
/// at `deadline`: the child, and its process group when it leads one, are killed and the
/// test panics with `label` and what the child had written to stdout and stderr.
pub fn wait_with_deadline(
    mut child: impl std::borrow::BorrowMut<std::process::Child>,
    label: &str,
    deadline: Duration,
) -> std::process::Output {
    use std::io::Read;
    use std::sync::mpsc;
    use std::sync::{Arc, Mutex};
    use std::time::Instant;

    let child = child.borrow_mut();
    let limit = Instant::now() + deadline;
    // Closed, as `wait_with_output` does, so a child that reads its input sees the end.
    drop(child.stdin.take());
    // The readers keep what they have read in shared buffers, so the panic can show it even
    // when a descendant holds a pipe open and the readers never see the end of it.
    let buffers = [
        Arc::new(Mutex::new(Vec::new())),
        Arc::new(Mutex::new(Vec::new())),
    ];
    let (done, readers_done) = mpsc::channel();
    let mut readers = 0;
    let pipes: [Option<Box<dyn Read + Send>>; 2] = [
        child
            .stdout
            .take()
            .map(|p| Box::new(p) as Box<dyn Read + Send>),
        child
            .stderr
            .take()
            .map(|p| Box::new(p) as Box<dyn Read + Send>),
    ];
    for (pipe, buffer) in pipes.into_iter().zip(&buffers) {
        let Some(mut pipe) = pipe else { continue };
        readers += 1;
        let (buffer, done) = (Arc::clone(buffer), done.clone());
        thread::spawn(move || {
            let mut chunk = [0u8; 4096];
            while let Ok(read) = pipe.read(&mut chunk) {
                if read == 0 {
                    break;
                }
                if let Ok(mut buffer) = buffer.lock() {
                    buffer.extend_from_slice(&chunk[..read]);
                }
            }
            done.send(()).ok();
        });
    }
    drop(done);

    let mut status = None;
    while Instant::now() < limit {
        match child.try_wait() {
            Ok(Some(ended)) => {
                status = Some(ended);
                break;
            }
            Ok(None) => thread::sleep(Duration::from_millis(10)),
            Err(error) => panic!("{label}: waiting for the child failed: {error}"),
        }
    }
    if let Some(status) = status {
        let mut finished = 0;
        while finished < readers
            && readers_done
                .recv_timeout(limit.saturating_duration_since(Instant::now()))
                .is_ok()
        {
            finished += 1;
        }
        if finished == readers {
            let [stdout, stderr] = buffers.map(|b| b.lock().map(|b| b.clone()).unwrap_or_default());
            return std::process::Output {
                status,
                stdout,
                stderr,
            };
        }
    }

    kill_with_group(child);
    // The readers end with the pipes; a moment lets them hand over the last bytes.
    thread::sleep(Duration::from_millis(200));
    let [stdout, stderr] = buffers.map(|b| {
        let bytes = b.lock().map(|b| b.clone()).unwrap_or_default();
        String::from_utf8_lossy(&bytes).into_owned()
    });
    panic!(
        "{label}: no end within {deadline:?}; the child and its group were killed\n--- stdout ---\n{stdout}\n--- stderr ---\n{stderr}"
    );
}

/// Kills `child`, and its process group when it leads one, then reaps it.
fn kill_with_group(child: &mut std::process::Child) {
    #[cfg(unix)]
    if let Some(pid) = i32::try_from(child.id())
        .ok()
        .and_then(rustix::process::Pid::from_raw)
    {
        // A child that did not call `process_group(0)` shares the test's own group, which
        // must stay alive.
        if rustix::process::getpgid(Some(pid)) == Ok(pid) {
            rustix::process::kill_process_group(pid, rustix::process::Signal::KILL).ok();
        }
    }
    child.kill().ok();
    child.wait().ok();
}

/// [`wait_with_deadline`] for a command that is run to its end with its output captured, as
/// `Command::output` does.
pub fn output_with_deadline(
    command: &mut Process,
    label: &str,
    deadline: Duration,
) -> std::process::Output {
    use std::process::Stdio;
    let child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap_or_else(|error| panic!("{label}: the command did not start: {error}"));
    wait_with_deadline(child, label, deadline)
}

#[cfg(all(test, target_os = "linux"))]
mod deadline_tests {
    use super::*;
    use std::os::unix::process::CommandExt;
    use std::process::Stdio;

    fn shell(script: &str) -> Process {
        let mut command = Process::new("sh");
        command
            .args(["-c", script])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        command
    }

    fn gone(pid: i32) -> bool {
        // A killed process nobody has reaped yet is a zombie: it is stopped all the same.
        for _ in 0..50 {
            match std::fs::read_to_string(format!("/proc/{pid}/stat")) {
                Err(_) => return true,
                Ok(stat)
                    if stat
                        .rsplit(')')
                        .next()
                        .is_some_and(|r| r.trim_start().starts_with('Z')) =>
                {
                    return true;
                }
                Ok(_) => thread::sleep(Duration::from_millis(100)),
            }
        }
        false
    }

    #[test]
    fn a_child_that_never_ends_is_killed_with_its_group_and_its_output_is_in_the_panic() {
        let dir = TempDir::new().unwrap();
        let pid_file = dir.path().join("grandchild");
        let script = format!(
            "sleep 1000 & echo $! > {}; echo out-line; echo err-line >&2; wait",
            pid_file.display()
        );
        let child = shell(&script).process_group(0).spawn().unwrap();
        let child_pid = i32::try_from(child.id()).unwrap();
        let started = std::time::Instant::now();
        let caught = std::panic::catch_unwind(|| {
            wait_with_deadline(child, "the sleeper", Duration::from_secs(1))
        });
        let message = *caught
            .expect_err("the wait must panic")
            .downcast::<String>()
            .unwrap();
        assert!(started.elapsed() < Duration::from_secs(5), "{message}");
        for needed in ["the sleeper", "out-line", "err-line"] {
            assert!(message.contains(needed), "{needed} missing from: {message}");
        }
        assert!(gone(child_pid), "the child is still running");
        let grandchild: i32 = std::fs::read_to_string(&pid_file)
            .unwrap()
            .trim()
            .parse()
            .unwrap();
        assert!(gone(grandchild), "the grandchild is still running");
    }

    #[test]
    fn a_child_that_ends_in_time_gives_its_output_and_code() {
        let child = shell("echo hello; echo oops >&2; exit 3").spawn().unwrap();
        let output = wait_with_deadline(child, "the quick one", Duration::from_secs(30));
        assert_eq!(output.status.code(), Some(3));
        assert_eq!(String::from_utf8(output.stdout).unwrap(), "hello\n");
        assert_eq!(String::from_utf8(output.stderr).unwrap(), "oops\n");
    }

    #[test]
    fn output_with_deadline_runs_a_command_to_its_end() {
        let output = output_with_deadline(
            &mut shell("echo done; exit 2"),
            "the command",
            Duration::from_secs(30),
        );
        assert_eq!(output.status.code(), Some(2));
        assert_eq!(String::from_utf8(output.stdout).unwrap(), "done\n");
    }
}

// The content of a drive, read from the server as the refs of the old store were read.

/// The drive a content reference names: `drive-content/DRV-0001` or
/// `DRV-0001`.
fn drive_named(reference: &str) -> minifactory_model::DriveId {
    reference
        .rsplit('/')
        .next()
        .and_then(|id| id.parse().ok())
        .expect("a drive identifier")
}

/// The saves of the drive `reference` names, oldest first.
fn saves_of(dir: &Path, reference: &str) -> Vec<minifactory_cli::state::DriveSave> {
    open(dir)
        .drive_history(drive_named(reference))
        .unwrap_or_default()
}

/// Whether the drive `reference` names holds a save.
pub fn has_ref(dir: &Path, reference: &str) -> bool {
    !saves_of(dir, reference).is_empty()
}

/// The subjects of the saves of the drive `reference` names, oldest first: `DRV-0001:`
/// and the message of the save.
pub fn subjects(dir: &Path, reference: &str) -> Vec<String> {
    let id = drive_named(reference);
    saves_of(dir, reference)
        .into_iter()
        .map(|save| format!("{id}: {}", save.message))
        .collect()
}

/// The files of the last save of the drive `reference` names, sorted.
pub fn files_at(dir: &Path, reference: &str) -> Vec<String> {
    let id = drive_named(reference);
    let store = open(dir);
    let saves = store.drive_history(id).unwrap_or_default();
    if saves.is_empty() {
        return Vec::new();
    }
    store
        .drive_save_files(id, saves.len(), HUMAN_ACTOR)
        .unwrap()
        .into_iter()
        .map(|(path, _)| path)
        .collect()
}

/// A plain `std` command for the binary run in `dir`, given the token of the server of the
/// repository that holds `dir`: for the tests that spawn it and wait on the child
/// themselves.
pub fn bin(dir: impl AsRef<Path>) -> std::process::Command {
    let mut command = std::process::Command::new(assert_cmd::cargo::cargo_bin("minifactory"));
    if let Some(token) = token_of(dir.as_ref()) {
        command.env("MINIFACTORY_TOKEN", token);
    }
    command.current_dir(dir.as_ref());
    command
}
