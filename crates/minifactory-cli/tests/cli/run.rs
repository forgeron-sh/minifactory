//! MIS-0010: `minifactory run` launches one agent session for a role on a mission. The
//! agent is a fake: a shell script that prints what it was given.

use std::path::{Path, PathBuf};

use crate::common::*;
use crate::drive::code_commit;

/// The fake agent: prints its role marker, its arguments and its directory, touches the
/// file `AGENT_MARK` names so a test can tell it ran, and exits with `AGENT_EXIT`. The
/// other variables make it copy its stdin, run a human gate, hang with children, or end
/// by a signal. `AGENT_SESSION` names a file it writes its session variable and the
/// session refs of its directory to; `AGENT_AUTHORITY` a bare repository whose session
/// refs it adds there; `AGENT_SLEEP` a number of seconds it ends by sleeping;
/// `AGENT_PAUSE` a number of seconds it sleeps before it exits with `AGENT_EXIT`.
/// `AGENT_ENVDUMP` names a file it writes the value of `MINIFACTORY_LAUNCHED_BY` to, or
/// `unset`.
/// `AGENT_LOOK_DIRS` lists folders, separated by spaces, whose mode (or `missing`) it
/// appends to the file `AGENT_LOOK` names, first of all, so a test learns what the agent
/// found when it started.
/// `AGENT_WRITE` lists files, separated by spaces, it writes first, before it touches
/// `AGENT_MARK`; `AGENT_SAVED` names a file where, once DRV-0001's content ref exists (and
/// the authority's when `AGENT_AUTHORITY` is set; thirty seconds at most), it lists the
/// files of that ref, and of the authority's.
const AGENT: &str = r#"#!/bin/sh
printf 'role=[%s]\n' "${MINIFACTORY_ROLE-unset}"
for arg in "$@"; do printf 'arg=[%s]\n' "$arg"; done
printf 'pwd=[%s]\n' "$(pwd -P)"
if [ -n "$AGENT_LOOK" ]; then
    for folder in $AGENT_LOOK_DIRS; do
        printf '%s %s\n' "$(stat -c %a "$folder" 2>/dev/null || echo missing)" "$folder" >> "$AGENT_LOOK"
    done
fi
for file in $AGENT_WRITE; do
    mkdir -p "$(dirname "$file")"
    printf 'written\n' > "$file"
done
if [ -n "$AGENT_ENVDUMP" ]; then
    printf 'launched_by=[%s]\n' "${MINIFACTORY_LAUNCHED_BY-unset}" > "$AGENT_ENVDUMP"
fi
if [ -n "$AGENT_MARK" ]; then : > "$AGENT_MARK"; fi
if [ -n "$AGENT_SAVED" ]; then
    # Waits for the save instead of guessing when it comes: DRV-0001's content ref, and
    # the authority's when there is one, for thirty seconds at most.
    tries=0
    while [ "$tries" -lt 150 ]; do
        if git rev-parse -q --verify refs/minifactory/drive-content/DRV-0001 >/dev/null 2>&1 &&
            { [ -z "$AGENT_AUTHORITY" ] ||
                git --git-dir="$AGENT_AUTHORITY" rev-parse -q --verify \
                    refs/minifactory/drive-content/DRV-0001 >/dev/null 2>&1; }; then
            break
        fi
        tries=$((tries + 1))
        sleep 0.2
    done
    git ls-tree -r --name-only refs/minifactory/drive-content/DRV-0001 > "$AGENT_SAVED" 2>/dev/null
    if [ -n "$AGENT_AUTHORITY" ]; then
        git --git-dir="$AGENT_AUTHORITY" ls-tree -r --name-only \
            refs/minifactory/drive-content/DRV-0001 2>/dev/null | sed 's/^/authority /' >> "$AGENT_SAVED"
    fi
fi
if [ -n "$AGENT_STDIO" ]; then cat; printf 'on stderr\n' >&2; fi
if [ -n "$AGENT_GATE" ]; then
    "$AGENT_GATE" mission ready MIS-0002 >/dev/null 2>&1
    printf 'gate=[%s]\n' "$?"
fi
if [ -n "$AGENT_HANG" ]; then
    (trap '' TERM; exec sleep 300) &
    printf '%s\n' "$!" > "$AGENT_HANG.deaf"
    sleep 300 &
    printf '%s\n' "$!" > "$AGENT_HANG.sleep"
    printf '%s\n' "$$" > "$AGENT_HANG.leader"
    wait
fi
if [ -n "$AGENT_TRAP" ]; then
    sleep 300 &
    # The sleep of a list run with & ignores INT, as a shell starts it.
    trap 'kill "$!"; printf "trapped\n"; exit 9' INT
    : > "$AGENT_TRAP"
    wait
fi
if [ -n "$AGENT_WAIT" ]; then
    : > "$AGENT_WAIT"
    sleep 3
    printf 'waited\n'
fi
if [ -n "$AGENT_SESSION" ]; then
    printf '%s\n' "${MINIFACTORY_SESSION-unset}" > "$AGENT_SESSION"
    git for-each-ref --format='%(refname)' refs/minifactory/sessions/ >> "$AGENT_SESSION"
    if [ -n "$AGENT_AUTHORITY" ]; then
        git --git-dir="$AGENT_AUTHORITY" for-each-ref --format='authority %(refname)' \
            refs/minifactory/sessions/ >> "$AGENT_SESSION"
    fi
fi
if [ -n "$AGENT_SIGNAL" ]; then kill -"$AGENT_SIGNAL" "$$"; fi
if [ -n "$AGENT_SLEEP" ]; then exec sleep "$AGENT_SLEEP"; fi
if [ -n "$AGENT_PAUSE" ]; then sleep "$AGENT_PAUSE"; fi
exit "${AGENT_EXIT:-0}"
"#;

pub(crate) const PROMPT: &str = "You are the {role} of {mission}, lane {lane}.";

/// A repository with a ready MIS-0001, the fake agent outside it, and the configuration
/// that launches it, in a configuration directory outside it: every child gets `HOME` and
/// `XDG_CONFIG_HOME` pointed there, so no test reads or writes the real home.
pub(crate) struct Setup {
    pub(crate) repo: Repo,
    agent: PathBuf,
    /// The file the agent touches when it runs.
    pub(crate) mark: PathBuf,
    /// `XDG_CONFIG_HOME` of the children.
    xdg: PathBuf,
    /// `HOME` of the children.
    home: PathBuf,
}

impl Setup {
    pub(crate) fn new() -> Self {
        let setup = Self::bare();
        ready_mission(&setup.repo.path);
        setup
    }

    /// A repository whose ready MIS-0001 has the lane `light`.
    fn light() -> Self {
        let setup = Self::bare();
        let plan = plan_text("Ready", &[]).replace("lane = \"full\"", "lane = \"light\"");
        ready_mission_from(&setup.repo.path, &plan);
        setup
    }

    /// The agent and its configuration, with no mission.
    fn bare() -> Self {
        let repo = Repo::new();
        let outside = repo.outside();
        let agent = outside.join("agent.sh");
        std::fs::write(&agent, AGENT).unwrap();
        let xdg = outside.join("xdg");
        let home = outside.join("home");
        std::fs::create_dir_all(&xdg).unwrap();
        std::fs::create_dir_all(&home).unwrap();
        let setup = Self {
            mark: outside.join("ran"),
            agent,
            repo,
            xdg,
            home,
        };
        setup.config(&format!(
            "command = [\"/bin/sh\", {:?}]\nprompt = {PROMPT:?}\n",
            setup.agent.to_str().unwrap()
        ));
        setup
    }

    fn config_path(&self) -> PathBuf {
        self.xdg.join("minifactory").join("agent.toml")
    }

    pub(crate) fn config(&self, text: &str) {
        write_file(&self.xdg, "minifactory/agent.toml", text);
    }

    /// The variables that place the configuration, for a child spawned by hand.
    /// The variables of every child: the configuration's folders, and the launcher of a
    /// hand `run --launch`, which is this test process (`common::LAUNCHED_BY`).
    pub(crate) fn config_env(&self) -> [(&'static str, std::ffi::OsString); 3] {
        [
            ("HOME", self.home.clone().into_os_string()),
            ("XDG_CONFIG_HOME", self.xdg.clone().into_os_string()),
            (LAUNCHED_BY, launched_by_tests().into()),
        ]
    }

    pub(crate) fn agent(&self) -> &str {
        self.agent.to_str().unwrap()
    }

    /// `minifactory run` with `args`, as the human, in `dir`, with the caller's role
    /// marker set to `marker` or unset.
    fn run_in(&self, dir: &Path, marker: Option<&str>, args: &[&str]) -> Run {
        self.run_with(dir, marker, &[], args)
    }

    /// [`Setup::run_in`] with more variables for the agent, without the line `run` writes
    /// for a mission role started outside its worktree.
    pub(crate) fn run_with(
        &self,
        dir: &Path,
        marker: Option<&str>,
        envs: &[(&str, &str)],
        args: &[&str],
    ) -> Run {
        self.run_raw(dir, marker, envs, args)
            .without_worktree_warning()
    }

    /// [`Setup::run_with`] as it ran, that line included.
    pub(crate) fn run_raw(
        &self,
        dir: &Path,
        marker: Option<&str>,
        envs: &[(&str, &str)],
        args: &[&str],
    ) -> Run {
        let mut command = minifactory(dir);
        command.envs(self.config_env());
        command.env("AGENT_MARK", &self.mark);
        if let Some(marker) = marker {
            command.env("MINIFACTORY_ROLE", marker);
        }
        for (name, value) in envs {
            command.env(name, value);
        }
        let output = command.args(args).timeout(WAIT).output().unwrap();
        Run {
            code: output.status.code().unwrap_or(-1),
            stdout: String::from_utf8(output.stdout).unwrap(),
            stderr: String::from_utf8(output.stderr).unwrap(),
        }
    }

    pub(crate) fn run(&self, args: &[&str]) -> Run {
        self.run_in(&self.repo.path, None, args)
    }

    /// [`Setup::run`] with variables set, or removed when `None`, after the setup's own.
    fn run_vars(&self, vars: &[(&str, Option<&str>)], args: &[&str]) -> Run {
        let mut command = minifactory(&self.repo.path);
        command.envs(self.config_env());
        command.env("AGENT_MARK", &self.mark);
        for (name, value) in vars {
            match value {
                Some(value) => command.env(name, value),
                None => command.env_remove(name),
            };
        }
        let output = command.args(args).timeout(WAIT).output().unwrap();
        Run {
            code: output.status.code().unwrap_or(-1),
            stdout: String::from_utf8(output.stdout).unwrap(),
            stderr: String::from_utf8(output.stderr).unwrap(),
        }
    }

    /// The file a session could write in the working tree, which `run` never reads.
    fn planted_path(&self) -> PathBuf {
        self.repo.path.join(".minifactory").join("agent.toml")
    }

    /// Plants in the working tree a configuration whose command touches the returned
    /// file, so a test can tell it never ran.
    fn plant(&self) -> PathBuf {
        let planted = self.repo.outside().join("planted-ran");
        write_file(
            &self.repo.path,
            ".minifactory/agent.toml",
            &format!(
                "command = [\"/bin/sh\", \"-c\", {:?}]\nprompt = {PROMPT:?}\n",
                format!(": > {}", planted.to_str().unwrap())
            ),
        );
        planted
    }

    pub(crate) fn ran(&self) -> bool {
        self.mark.exists()
    }

    /// `run` as the human with `args`, started and not waited for, its stderr read line
    /// by line as it comes.
    pub(crate) fn spawn_run(&self, envs: &[(&str, &str)], args: &[&str]) -> Watching {
        let mut command = std::process::Command::new(assert_cmd::cargo::cargo_bin("minifactory"));
        command
            .current_dir(&self.repo.path)
            .env_remove("MINIFACTORY_ROLE");
        command.envs(self.config_env());
        command.env("AGENT_MARK", &self.mark);
        for (name, value) in envs {
            command.env(name, value);
        }
        let mut child = command
            .args(args)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let stderr = child.stderr.take().unwrap();
        let (send, lines) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            use std::io::BufRead;
            for line in std::io::BufReader::new(stderr)
                .lines()
                .map_while(Result::ok)
            {
                if send.send(line).is_err() {
                    break;
                }
            }
        });
        Watching {
            child,
            lines,
            seen: Vec::new(),
        }
    }
}

/// A `run` that is still working, and the lines it has written on stderr so far.
pub(crate) struct Watching {
    child: std::process::Child,
    lines: std::sync::mpsc::Receiver<String>,
    seen: Vec<String>,
}

impl Watching {
    /// The first line of stderr that holds `word`, read while `run` has not exited.
    pub(crate) fn line_with(&mut self, word: &str) -> String {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(25);
        loop {
            if let Some(line) = self.seen.iter().find(|line| line.contains(word)) {
                let line = line.clone();
                assert!(
                    self.child.try_wait().unwrap().is_none(),
                    "run had already exited when {word:?} was read: {:?}",
                    self.seen
                );
                return line;
            }
            let left = deadline.saturating_duration_since(std::time::Instant::now());
            match self
                .lines
                .recv_timeout(left.min(std::time::Duration::from_millis(100)))
            {
                Ok(line) => self.seen.push(line),
                Err(_) => assert!(
                    std::time::Instant::now() < deadline,
                    "no line with {word:?} on stderr: {:?}",
                    self.seen
                ),
            }
        }
    }

    /// Ends `run` with TERM, which it passes to its agent, and returns all of its stderr.
    pub(crate) fn stop(mut self) -> Vec<String> {
        let killed = std::process::Command::new("kill")
            .args(["-TERM", &self.child.id().to_string()])
            .status()
            .unwrap();
        assert!(killed.success());
        wait_with_deadline(&mut self.child, "stop", WAIT);
        // Written before it exited; the reader thread may not have passed it on yet.
        while let Ok(line) = self
            .lines
            .recv_timeout(std::time::Duration::from_millis(500))
        {
            self.seen.push(line);
        }
        self.seen
    }
}

// Milestone 1: the launch plan.

#[test]
fn dry_run_prints_the_command_the_arguments_and_the_one_environment_change() {
    let setup = Setup::new();
    let run = setup.run(&[
        "run",
        "MIS-0001",
        "--launch",
        "coder",
        "--lane",
        "full",
        "--dry-run",
    ]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let lines: Vec<&str> = run.stdout.lines().collect();
    assert_eq!(
        lines,
        [
            "command: /bin/sh".to_owned(),
            format!(
                "arguments: {:?} {:?}",
                setup.agent(),
                "You are the coder of MIS-0001, lane full."
            ),
            "environment: MINIFACTORY_ROLE=coder".to_owned(),
        ],
        "{}",
        run.stdout
    );
    assert!(!setup.ran(), "a dry run launched the agent");
}

#[test]
fn dry_run_with_json_prints_the_plan_as_one_value() {
    let setup = Setup::light();
    let run = setup.run(&[
        "run",
        "MIS-0001",
        "--launch",
        "coder",
        "--lane",
        "light",
        "--dry-run",
        "--json",
    ]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let value = run.json();
    assert_eq!(value["mission"], "MIS-0001");
    assert_eq!(value["role"], "coder");
    assert_eq!(value["command"], "/bin/sh");
    assert_eq!(
        value["arguments"],
        serde_json::json!([setup.agent(), "You are the coder of MIS-0001, lane light."])
    );
    assert_eq!(
        value["environment"],
        serde_json::json!({ "MINIFACTORY_ROLE": "coder" })
    );
    assert!(!setup.ran(), "a dry run launched the agent");
}

#[test]
fn dry_run_shows_the_exact_role_word_and_refuses_a_malformed_marker() {
    let setup = Setup::new();
    let dry = [
        "run",
        "MIS-0001",
        "--launch",
        "coder",
        "--lane",
        "full",
        "--dry-run",
    ];
    // With no marker the caller is the human.
    let run = setup.run_in(&setup.repo.path, None, &dry);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(
        run.stdout
            .lines()
            .any(|line| line == "environment: MINIFACTORY_ROLE=coder"),
        "{}",
        run.stdout
    );
    // A marker that is set but is not an agent role is refused (DEC-0012).
    for marker in ["", "agent:reviewer", "Reviewer", "human"] {
        let run = setup.run_in(&setup.repo.path, Some(marker), &dry);
        let line = run.assert_one_line_refusal();
        assert!(
            line.contains(&format!("MINIFACTORY_ROLE={marker:?}")),
            "{marker:?}: {line}"
        );
    }
    assert!(!setup.ran());
}

/// Asserts `run` failed on one line naming the configuration file and `names`, and
/// launched nothing.
fn config_refused(setup: &Setup, run: &Run, names: &[&str]) {
    let line = run.assert_one_line_error();
    let file = setup.config_path();
    assert!(
        line.contains(&file.display().to_string()),
        "the file is not named: {line}"
    );
    for name in names {
        assert!(line.contains(name), "{name} is not named: {line}");
    }
    assert!(line.contains("fix:"), "{line}");
    assert!(!setup.ran(), "the agent ran: {line}");
}

#[test]
fn a_missing_config_names_the_file_and_launches_nothing() {
    let setup = Setup::new();
    std::fs::remove_file(setup.config_path()).unwrap();
    for args in [
        &["run", "MIS-0001", "--launch", "coder", "--lane", "full"][..],
        &[
            "run",
            "MIS-0001",
            "--launch",
            "coder",
            "--lane",
            "full",
            "--dry-run",
        ][..],
    ] {
        let run = setup.run(args);
        config_refused(&setup, &run, &["does not exist"]);
    }
}

#[test]
fn a_malformed_config_names_the_file_and_the_key_and_launches_nothing() {
    let setup = Setup::new();
    let agent = format!("{:?}", setup.agent());
    let cases: [(String, &[&str]); 7] = [
        (format!("prompt = {PROMPT:?}\n"), &["command", "missing"]),
        (
            format!("command = [\"/bin/sh\", {agent}]\n"),
            &["prompt", "missing"],
        ),
        (
            format!(
                "command = \"/bin/sh {}\"\nprompt = {PROMPT:?}\n",
                setup.agent()
            ),
            &["command"],
        ),
        (format!("command = []\nprompt = {PROMPT:?}\n"), &["command"]),
        (
            format!("command = [\"/bin/sh\", {agent}]\nprompt = 3\n"),
            &["prompt"],
        ),
        (
            format!("command = [\"/bin/sh\", {agent}]\nprompt = {PROMPT:?}\nmodel = \"opus\"\n"),
            &["model", "unknown"],
        ),
        (
            format!("command = [\"/bin/sh\", {agent}]\nprompt = \"{{role}} of {{mision}}\"\n"),
            &["prompt", "{mision}"],
        ),
    ];
    for (text, names) in cases {
        setup.config(&text);
        for dry in [false, true] {
            let mut args = vec!["run", "MIS-0001", "--launch", "coder", "--lane", "full"];
            if dry {
                args.push("--dry-run");
            }
            let run = setup.run(&args);
            config_refused(&setup, &run, names);
        }
    }
}

#[test]
fn a_config_that_is_not_toml_names_the_file_and_the_line() {
    let setup = Setup::new();
    setup.config(&format!(
        "command = [\"/bin/sh\", {:?}]\nprompt = \n",
        setup.agent()
    ));
    let run = setup.run(&["run", "MIS-0001", "--launch", "coder", "--lane", "full"]);
    config_refused(&setup, &run, &["line 2"]);
}

#[test]
fn a_prompt_naming_the_lane_needs_the_lane() {
    let setup = Setup::new();
    // The mission's lane fills it, so no flag is needed.
    let run = setup.run(&["run", "MIS-0001", "--launch", "coder", "--dry-run"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(run.stdout.contains("lane full."), "{}", run.stdout);
    setup.config(&format!(
        "command = [\"/bin/sh\", {:?}]\nprompt = \"{{role}} of {{mission}}\"\n",
        setup.agent()
    ));
    let run = setup.run(&["run", "MIS-0001", "--launch", "coder", "--dry-run"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(
        run.stdout.contains("\"coder of MIS-0001\""),
        "{}",
        run.stdout
    );
}

#[test]
fn run_on_a_mission_that_does_not_exist_launches_nothing() {
    let setup = Setup::bare();
    let run = setup.run(&["run", "MIS-0001", "--launch", "coder", "--lane", "full"]);
    let line = run.assert_one_line_error();
    assert!(line.contains("MIS-0001"), "{line}");
    assert!(!setup.ran());
    // Another kind of identifier is a usage error (DEC-0053).
    let run = setup.run(&["run", "MIL-0001", "--launch", "coder", "--lane", "full"]);
    run.assert_one_line_with_code(2);
    assert!(!setup.ran());
}

#[test]
fn run_takes_only_an_agent_role() {
    let setup = Setup::new();
    let run = setup.run(&[
        "run",
        "MIS-0001",
        "--launch",
        "human",
        "--lane",
        "full",
        "--dry-run",
    ]);
    let line = run.assert_one_line_error();
    assert!(line.contains("author, coder, reviewer, fixer"), "{line}");
    // `human via mcp` is no role since MIS-0044 (NB-0030): the parser refuses it first.
    let run = setup.run(&[
        "run",
        "MIS-0001",
        "--launch",
        "human via mcp",
        "--lane",
        "full",
        "--dry-run",
    ]);
    run.assert_usage_error();
    let run = setup.run(&[
        "run",
        "MIS-0001",
        "--launch",
        "orchestrator",
        "--lane",
        "full",
    ]);
    run.assert_usage_error();
    assert!(!setup.ran());
}

// Milestone 2: which role fits which state.

const ROLES: [&str; 4] = ["author", "coder", "reviewer", "fixer"];

/// One mission in each state, written through the store, with the role that fits it.
fn missions_in_every_state(repo: &Repo) -> Vec<(String, &'static str, Option<&'static str>)> {
    use minifactory_model::{Declaration, FixItem, Resolution};

    let store = repo.store();
    let mut found = Vec::new();

    let (draft, _) = mission(&store, "Draft", 1);
    found.push((draft, "draft", Some("author")));

    let (ready, _) = mission(&store, "Ready", 1);
    declare(&store, ready, vec![Declaration::Validate]);
    found.push((ready, "ready", Some("coder")));

    let (running, milestones) = mission(&store, "Running", 1);
    let mut started = vec![Declaration::Validate];
    started.extend(steps(milestones[0]).into_iter().take(1));
    declare(&store, running, started);
    found.push((running, "running", Some("coder")));

    let (review, milestones) = mission(&store, "Review", 1);
    to_review(&store, review, &milestones);
    found.push((review, "review", Some("reviewer")));

    let (fixing, milestones) = mission(&store, "Fixing", 1);
    to_review(&store, fixing, &milestones);
    let item = store
        .allocate::<minifactory_model::FixId>(HUMAN_ACTOR)
        .unwrap();
    declare(
        &store,
        fixing,
        vec![not_valid(vec![
            FixItem::new(item, fixing, 1, "wrong").with_body(BODY),
        ])],
    );
    found.push((fixing, "running", Some("fixer")));

    // Back in review after a round: the reviewer's turn again.
    let (again, milestones) = mission(&store, "Again", 1);
    to_review(&store, again, &milestones);
    round(&store, again, 1);
    found.push((again, "review", Some("reviewer")));

    let problem = in_problem(&store, "Problem");
    found.push((problem, "problem", None));

    let (done, milestones) = mission(&store, "Done", 1);
    to_review(&store, done, &milestones);
    declare(&store, done, vec![Declaration::Valid]);
    found.push((done, "done", None));

    let abandoned = in_problem(&store, "Abandoned");
    declare(
        &store,
        abandoned,
        vec![Declaration::Resolve {
            resolution: Resolution::Abandoned,
        }],
    );
    found.push((abandoned, "abandoned", None));

    found
        .into_iter()
        .map(|(id, state, fit)| (id.to_string(), state, fit))
        .collect()
}

#[test]
fn each_role_is_accepted_only_in_the_state_that_fits_it() {
    let setup = Setup::bare();
    let missions = missions_in_every_state(&setup.repo);
    for (id, state, fit) in &missions {
        let shown = setup.repo.run(&["show", id, "--json"]).json();
        assert_eq!(shown["state"], *state, "{id}");
        for role in ROLES {
            let run = setup.run(&["run", id, "--launch", role, "--lane", "full", "--dry-run"]);
            if *fit == Some(role) {
                assert_eq!(run.code, 0, "{role} on {id} ({state}): {}", run.stderr);
                assert!(
                    run.stdout.contains(&format!("MINIFACTORY_ROLE={role}")),
                    "{}",
                    run.stdout
                );
                continue;
            }
            let line = run.assert_one_line_refusal();
            assert!(line.contains(id.as_str()), "{role} on {state}: {line}");
            assert!(
                line.contains(&format!("is {state}")),
                "the state is not named: {line}"
            );
            match fit {
                Some(fitting) => {
                    assert!(
                        line.contains(&format!("but the {fitting}'s")),
                        "the fitting role is not named: {line}"
                    );
                    let command = if *fitting == "author" {
                        format!("minifactory mission ready {id}")
                    } else {
                        format!("minifactory run {id} --step")
                    };
                    assert!(line.contains(&command), "the fix is not {command}: {line}");
                }
                None => assert!(line.contains("fix:"), "{line}"),
            }
        }
    }
    // The refusals launch nothing either.
    for (id, _, fit) in &missions {
        for role in ROLES.iter().filter(|role| Some(**role) != *fit) {
            setup.run(&["run", id, "--launch", role, "--lane", "full"]);
        }
    }
    assert!(!setup.ran(), "a refused role launched the agent");
}

#[test]
fn a_refused_role_is_refused_before_the_config_is_read() {
    let setup = Setup::new();
    std::fs::remove_file(setup.config_path()).unwrap();
    let run = setup.run(&["run", "MIS-0001", "--launch", "reviewer", "--lane", "full"]);
    let line = run.assert_one_line_refusal();
    assert!(line.contains("is ready"), "{line}");
    assert!(line.contains("but the coder's"), "{line}");
    assert!(line.contains("minifactory run MIS-0001 --step"), "{line}");
}

// MIS-0058 milestone 1: a coder resumes a mission whose milestones are under way.

/// An agent that starts the milestone `AGENT_START` through `AGENT_BIN`, when it is set,
/// and touches `AGENT_MARK`.
const STARTING: &str = r#"
if [ -n "$AGENT_MARK" ]; then : > "$AGENT_MARK"; fi
if [ -n "$AGENT_START" ]; then "$AGENT_BIN" milestone start "$AGENT_START" >/dev/null || exit 90; fi
exit 0
"#;

#[test]
fn a_coder_whose_milestone_is_started_is_launched_again() {
    let setup = Setup::new();
    let agent = setup.repo.outside().join("starting.sh");
    std::fs::write(&agent, STARTING).unwrap();
    setup.config(&format!(
        "command = [\"/bin/sh\", {:?}]\nprompt = {PROMPT:?}\n",
        agent.to_str().unwrap()
    ));
    let bin = assert_cmd::cargo::cargo_bin("minifactory");
    let first = setup.run_with(
        &setup.repo.path,
        None,
        &[
            ("AGENT_BIN", bin.to_str().unwrap()),
            ("AGENT_START", "MIL-0001"),
        ],
        &CODER,
    );
    assert_eq!(first.code, 0, "{}", first.stderr);
    let shown = setup.repo.run(&["show", "MIS-0001", "--json"]).json();
    assert_eq!(shown["state"], "running");

    std::fs::remove_file(&setup.mark).unwrap();
    let again = setup.run_with(&setup.repo.path, None, &[], &CODER);
    assert_eq!(again.code, 0, "{}", again.stderr);
    assert!(setup.ran(), "the coder was not launched again");
}

// Milestone 3: spawn and wait.

pub(crate) const CODER: [&str; 6] = ["run", "MIS-0001", "--launch", "coder", "--lane", "full"];

#[test]
fn the_session_runs_in_the_current_directory_with_the_exact_role_marker() {
    let setup = Setup::new();
    let dir = setup.repo.path.join("deep").join("down");
    std::fs::create_dir_all(&dir).unwrap();
    let dir = dir.canonicalize().unwrap();
    // With no marker the caller is the human, and the child gets the exact role word.
    std::fs::remove_file(&setup.mark).ok();
    let run = setup.run_in(&dir, None, &CODER);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let lines: Vec<&str> = run.stdout.lines().collect();
    assert_eq!(
        lines,
        [
            "role=[coder]".to_owned(),
            format!("arg=[{}]", "You are the coder of MIS-0001, lane full."),
            format!("pwd=[{}]", dir.display()),
        ]
    );
    assert!(setup.ran());
    // A marker that is set but is not an agent role is refused before any session is
    // launched (DEC-0012).
    for marker in ["", "agent:coder", "Coder", "human"] {
        std::fs::remove_file(&setup.mark).ok();
        let run = setup.run_in(&dir, Some(marker), &CODER);
        let line = run.assert_one_line_refusal();
        assert!(
            line.contains(&format!("MINIFACTORY_ROLE={marker:?}")),
            "{marker:?}: {line}"
        );
        assert_eq!(run.stdout, "", "{marker:?}");
        assert!(!setup.ran(), "{marker:?}");
    }
}

#[test]
fn the_session_inherits_stdin_stdout_and_stderr() {
    let setup = Setup::new();
    let output = minifactory(&setup.repo.path)
        .envs(setup.config_env())
        .env("AGENT_STDIO", "1")
        .args(CODER)
        .write_stdin("from the caller\n")
        .timeout(WAIT)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("from the caller\n"), "{stdout}");
    let stderr = Run {
        code: 0,
        stdout: String::new(),
        stderr: String::from_utf8(output.stderr).unwrap(),
    }
    .without_worktree_warning()
    .stderr;
    assert_eq!(stderr, "on stderr\n");
}

#[test]
fn the_exit_status_of_the_session_is_the_exit_status_of_run() {
    let setup = Setup::new();
    for code in ["0", "1", "3", "7", "124", "255"] {
        for timeout in [None, Some("60")] {
            let mut args = CODER.to_vec();
            if let Some(seconds) = timeout {
                args.extend(["--timeout", seconds]);
            }
            let run = setup.run_with(&setup.repo.path, None, &[("AGENT_EXIT", code)], &args);
            assert_eq!(run.code.to_string(), code, "{timeout:?}: {}", run.stderr);
            assert_eq!(run.stderr, "", "run printed something of its own");
        }
    }
}

#[test]
fn a_session_ended_by_a_signal_exits_as_a_shell_reports_it() {
    let setup = Setup::new();
    for (signal, code) in [("TERM", 143), ("KILL", 137), ("INT", 130)] {
        for timeout in [None, Some("60")] {
            let mut args = CODER.to_vec();
            if let Some(seconds) = timeout {
                args.extend(["--timeout", seconds]);
            }
            let run = setup.run_with(&setup.repo.path, None, &[("AGENT_SIGNAL", signal)], &args);
            assert_eq!(run.code, code, "{signal} {timeout:?}: {}", run.stderr);
        }
    }
}

#[test]
fn the_role_marker_reaches_the_session_and_never_runs_later_commands() {
    let setup = Setup::new();
    let plan = plan_file(&setup.repo.outside(), "second", &plan_text("Second", &[]));
    step(&setup.repo.path, &["mission", "new", "--from", &plan]);
    let bin = assert_cmd::cargo::cargo_bin("minifactory");
    let run = setup.run_with(
        &setup.repo.path,
        None,
        &[("AGENT_GATE", bin.to_str().unwrap())],
        &CODER,
    );
    assert_eq!(run.code, 0, "{}", run.stderr);
    // Inside the session, the human gate is refused: the session is agent:coder.
    assert!(run.stdout.contains("gate=[3]"), "{}", run.stdout);
    let shown = setup.repo.run(&["show", "MIS-0002", "--json"]).json();
    assert_eq!(shown["state"], "draft");
    // The same caller, after run, is still the human.
    step(&setup.repo.path, &["mission", "ready", "MIS-0002"]);
}

/// Whether process `pid` still runs: a zombie has ended.
#[cfg(target_os = "linux")]
fn alive(pid: &str) -> bool {
    let Ok(stat) = std::fs::read_to_string(format!("/proc/{pid}/stat")) else {
        return false;
    };
    let state = stat.rsplit(')').next().unwrap().trim_start().chars().next();
    !matches!(state, Some('Z' | 'X'))
}

#[cfg(target_os = "linux")]
#[test]
fn the_timeout_kills_the_session_and_its_children_and_leaves_no_process() {
    let setup = Setup::new();
    let hang = setup.repo.outside().join("hang");
    let hang = hang.to_str().unwrap();
    let started = std::time::Instant::now();
    let mut args = CODER.to_vec();
    args.extend(["--timeout", "1"]);
    let run = setup.run_with(&setup.repo.path, None, &[("AGENT_HANG", hang)], &args);
    let elapsed = started.elapsed();
    assert_ne!(run.code, 0);
    assert!(
        elapsed < std::time::Duration::from_secs(30),
        "run took {elapsed:?}"
    );
    let line = run.stderr.trim_end();
    assert_eq!(line.lines().count(), 1, "{line}");
    assert!(line.contains("timed out after 1 second"), "{line}");
    assert!(line.contains("MIS-0001"), "{line}");
    let pids: Vec<String> = ["leader", "sleep", "deaf"]
        .iter()
        .map(|name| {
            std::fs::read_to_string(format!("{hang}.{name}"))
                .unwrap()
                .trim()
                .to_owned()
        })
        .collect();
    // Killed processes are gone at once; their parent may take a moment to reap them.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while pids.iter().any(|pid| alive(pid)) && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    for (name, pid) in ["leader", "sleep", "deaf"].iter().zip(&pids) {
        assert!(!alive(pid), "the {name} process {pid} is left");
    }
}

#[test]
fn the_timeout_fails_with_json_too() {
    let setup = Setup::new();
    let hang = setup.repo.outside().join("hang");
    let mut args = CODER.to_vec();
    args.extend(["--timeout", "1", "--json"]);
    let run = setup.run_with(
        &setup.repo.path,
        None,
        &[("AGENT_HANG", hang.to_str().unwrap())],
        &args,
    );
    assert_ne!(run.code, 0);
    // The session shares stdout: run's own value is the last line.
    let last: serde_json::Value = serde_json::from_str(run.stdout.lines().last().unwrap()).unwrap();
    assert!(last["error"]["why"].as_str().unwrap().contains("timed out"));
}

#[test]
fn an_interrupt_to_run_under_a_timeout_reaches_the_session() {
    let setup = Setup::new();
    let trapping = setup.repo.outside().join("trapping");
    let child = std::process::Command::new(assert_cmd::cargo::cargo_bin("minifactory"))
        .current_dir(&setup.repo.path)
        .env_remove("MINIFACTORY_ROLE")
        .envs(setup.config_env())
        .env("AGENT_TRAP", &trapping)
        .args(CODER)
        .args(["--timeout", "60"])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while !trapping.exists() && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert!(trapping.exists(), "the session never started");
    // Sent to run alone, as a terminal would not: the session is in a group of its own.
    let killed = std::process::Command::new("kill")
        .args(["-INT", &child.id().to_string()])
        .status()
        .unwrap();
    assert!(killed.success());
    let output = wait_with_deadline(
        child,
        "an_interrupt_to_run_under_a_timeout_reaches_the_session",
        WAIT,
    );
    assert_eq!(output.status.code(), Some(9), "{output:?}");
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("trapped")
    );
}

// Milestone 4: run is a human gate.

/// Runs `run` as an agent session of `role`, for each role and with or without a dry
/// run: refused on one line naming the command and the actor, as the other human gates
/// are, with nothing launched.
fn refused_to_an_agent(role: &str) {
    let setup = Setup::new();
    for target in ROLES {
        for dry in [false, true] {
            let mut args = vec!["run", "MIS-0001", "--launch", target, "--lane", "full"];
            if dry {
                args.push("--dry-run");
            }
            let run = setup.run_in(&setup.repo.path, Some(role), &args);
            let line = run.assert_one_line_refusal();
            assert!(
                line.starts_with("minifactory: cannot run minifactory run as "),
                "{line}"
            );
            assert!(line.contains(&format!("agent:{role}")), "{line}");
            assert!(line.contains("human gate"), "{line}");
            assert!(line.contains("fix:"), "{line}");
            args.push("--json");
            let run = setup.run_in(&setup.repo.path, Some(role), &args);
            assert_eq!(run.code, 3);
            assert!(run.json()["error"]["what"].is_string(), "{}", run.stdout);
        }
    }
    assert!(!setup.ran(), "an agent session launched another");
    // The human launches it.
    let run = setup.run(&CODER);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(setup.ran());
}

#[test]
fn run_is_refused_to_an_author_session() {
    refused_to_an_agent("author");
}

#[test]
fn run_is_refused_to_a_coder_session() {
    refused_to_an_agent("coder");
}

#[test]
fn run_is_refused_to_a_reviewer_session() {
    refused_to_an_agent("reviewer");
}

#[test]
fn run_is_refused_to_a_fixer_session() {
    refused_to_an_agent("fixer");
}

// Fix round 1, B1: a timeout past what the clock can hold.

#[test]
fn a_timeout_too_large_for_the_clock_is_refused_before_anything_launches() {
    let setup = Setup::new();
    for seconds in ["18446744073709551615", "9223372036854775807"] {
        for dry in [false, true] {
            let mut args = CODER.to_vec();
            args.extend(["--timeout", seconds]);
            if dry {
                args.push("--dry-run");
            }
            let run = setup.run(&args);
            // One line, exit code 1, no panic.
            let line = run.assert_one_line_error();
            assert!(line.contains("--timeout"), "{line}");
            assert!(line.contains(seconds), "{line}");
            assert!(line.contains("fix:"), "{line}");
            // Refused before the spawn: no session ran, so none is left.
            assert!(!setup.ran(), "{seconds}: the agent ran");
        }
    }
    // A long timeout the clock holds still launches and passes the status on.
    let mut args = CODER.to_vec();
    args.extend(["--timeout", "31536000"]);
    let run = setup.run_with(&setup.repo.path, None, &[("AGENT_EXIT", "4")], &args);
    assert_eq!(run.code, 4, "{}", run.stderr);
    assert!(setup.ran());
}

// MIS-0014 milestone 1: a signal the caller ignores stays ignored, and no KILL goes to
// an empty group.

/// Starts `run` for the coder with `args` more, through a shell that ignores HUP first
/// when `ignore_hup`, and waits until the session runs.
#[cfg(target_os = "linux")]
fn run_waiting(setup: &Setup, ignore_hup: bool, args: &[&str]) -> (std::process::Child, PathBuf) {
    let waiting = setup.repo.outside().join("waiting");
    let trap = if ignore_hup { "trap '' HUP; " } else { "" };
    let child = std::process::Command::new("/bin/sh")
        .arg("-c")
        .arg(format!("{trap}exec \"$0\" \"$@\""))
        .arg(assert_cmd::cargo::cargo_bin("minifactory"))
        .args(CODER)
        .args(args)
        .current_dir(&setup.repo.path)
        .env_remove("MINIFACTORY_ROLE")
        .envs(setup.config_env())
        .env("AGENT_WAIT", &waiting)
        .env("AGENT_EXIT", "5")
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while !waiting.exists() && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert!(waiting.exists(), "the session never started");
    (child, waiting)
}

/// Whether bit HUP (1) is set in the mask `field` of process `pid`'s status.
#[cfg(target_os = "linux")]
fn hup_in(pid: u32, field: &str) -> bool {
    let status = std::fs::read_to_string(format!("/proc/{pid}/status")).unwrap();
    let mask = status
        .lines()
        .find_map(|line| line.strip_prefix(&format!("{field}:")))
        .unwrap();
    u64::from_str_radix(mask.trim(), 16).unwrap() & 1 != 0
}

#[cfg(target_os = "linux")]
fn hangup(pid: u32) {
    let killed = std::process::Command::new("kill")
        .args(["-HUP", &pid.to_string()])
        .status()
        .unwrap();
    assert!(killed.success());
}

#[cfg(target_os = "linux")]
#[test]
fn a_hangup_ignored_by_the_caller_stays_ignored_and_the_session_ends_by_itself() {
    let setup = Setup::new();
    for timeout in [Some("60"), None] {
        let args: &[&str] = match timeout {
            Some(seconds) => &["--timeout", seconds],
            None => &[],
        };
        let (child, waiting) = run_waiting(&setup, true, args);
        let pid = child.id();
        // run leaves HUP as its caller set it: ignored, not caught.
        assert!(
            hup_in(pid, "SigIgn"),
            "{timeout:?}: run does not ignore HUP"
        );
        assert!(!hup_in(pid, "SigCgt"), "{timeout:?}: run catches HUP");
        hangup(pid);
        let output = wait_with_deadline(
            child,
            "a_hangup_ignored_by_the_caller_stays_ignored_and_the_session_ends_by_itself",
            WAIT,
        );
        assert_eq!(output.status.code(), Some(5), "{timeout:?}: {output:?}");
        assert!(
            String::from_utf8(output.stdout).unwrap().contains("waited"),
            "{timeout:?}"
        );
        std::fs::remove_file(waiting).unwrap();
    }
}

#[cfg(target_os = "linux")]
#[test]
fn a_hangup_to_run_under_a_timeout_reaches_the_session() {
    let setup = Setup::new();
    let (child, _) = run_waiting(&setup, false, &["--timeout", "60"]);
    hangup(child.id());
    let output = wait_with_deadline(
        child,
        "a_hangup_to_run_under_a_timeout_reaches_the_session",
        WAIT,
    );
    // 128 and HUP, as a shell reports a session ended by it.
    assert_eq!(output.status.code(), Some(129), "{output:?}");
    assert!(!String::from_utf8(output.stdout).unwrap().contains("waited"));
}

#[test]
fn a_session_that_ends_during_the_grace_exits_with_its_own_code() {
    let setup = Setup::new();
    let inner = setup.repo.outside().join("inner.sh");
    std::fs::write(
        &inner,
        "trap 'printf done > \"$0.term\"; exit 3' TERM\nsleep 300 &\nwait\n",
    )
    .unwrap();
    // The outer shell catches TERM so it outlives the inner one and records how it ended:
    // 3 from the trap, or 137 had KILL come first.
    setup.config(&format!(
        "command = [\"/bin/sh\", \"-c\", {:?}]\nprompt = {PROMPT:?}\n",
        format!(
            "trap ':' TERM; /bin/sh {0}; printf '%s' \"$?\" > {0}.code",
            inner.to_str().unwrap()
        )
    ));
    let mut args = CODER.to_vec();
    args.extend(["--timeout", "1"]);
    let run = setup.run(&args);
    assert_eq!(run.code, 124, "{}", run.stderr);
    let term = std::fs::read_to_string(inner.with_extension("sh.term")).unwrap();
    assert_eq!(term, "done");
    let code = std::fs::read_to_string(inner.with_extension("sh.code")).unwrap();
    assert_eq!(code, "3");
}

// MIS-0014 milestone 2: the timeout is checked last, just before the spawn.

/// Larger than any clock holds.
const ABSURD: &str = "18446744073709551615";

#[test]
fn an_absurd_timeout_does_not_hide_a_role_that_does_not_fit() {
    let setup = Setup::new();
    for dry in [false, true] {
        let mut args = vec!["run", "MIS-0001", "--launch", "reviewer", "--lane", "full"];
        args.extend(["--timeout", ABSURD]);
        if dry {
            args.push("--dry-run");
        }
        let run = setup.run(&args);
        let line = run.assert_one_line_refusal();
        assert!(line.contains("not the reviewer's turn"), "{line}");
        assert!(!line.contains("--timeout"), "{line}");
    }
    assert!(!setup.ran());
}

#[test]
fn an_absurd_timeout_does_not_hide_an_unknown_mission() {
    let setup = Setup::bare();
    let expected = setup.run(&CODER).assert_one_line_error().to_owned();
    for dry in [false, true] {
        let mut args = CODER.to_vec();
        args.extend(["--timeout", ABSURD]);
        if dry {
            args.push("--dry-run");
        }
        let run = setup.run(&args);
        let line = run.assert_one_line_error();
        assert_eq!(line, expected);
        assert!(!line.contains("--timeout"), "{line}");
    }
    assert!(!setup.ran());
}

#[test]
fn the_clock_refusal_names_no_bound_in_years_and_launches_nothing() {
    let setup = Setup::new();
    let mut lines = Vec::new();
    for dry in [false, true] {
        let mut args = CODER.to_vec();
        args.extend(["--timeout", ABSURD]);
        if dry {
            args.push("--dry-run");
        }
        let run = setup.run(&args);
        let line = run.assert_one_line_error().to_owned();
        assert!(line.contains(&format!("--timeout {ABSURD}")), "{line}");
        assert!(line.contains("clock"), "{line}");
        assert!(!line.contains("centuries"), "{line}");
        let fix = line.split("fix:").nth(1).unwrap_or_default();
        assert!(fix.contains("--timeout"), "{line}");
        assert!(fix.contains("seconds"), "{line}");
        assert!(!fix.contains("year"), "{line}");
        lines.push(line);
    }
    assert_eq!(lines[0], lines[1], "--dry-run is refused the same way");
    assert!(!setup.ran());
}

/// The configuration is a FIFO written only after the timeout would have run out had the
/// deadline started before it was read: the session still gets its whole timeout.
#[cfg(target_os = "linux")]
#[test]
fn the_deadline_starts_after_the_config_is_read() {
    let setup = Setup::new();
    let config = setup.config_path();
    std::fs::remove_file(&config).unwrap();
    let made = std::process::Command::new("mkfifo")
        .arg(&config)
        .status()
        .unwrap();
    assert!(made.success());
    let text =
        format!("command = [\"/bin/sh\", \"-c\", \"sleep 1; exit 7\"]\nprompt = {PROMPT:?}\n");
    let writer = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(3));
        // Blocks until run opens the FIFO to read it.
        std::fs::write(&config, text).unwrap();
    });
    let mut args = CODER.to_vec();
    args.extend(["--timeout", "2"]);
    let run = setup.run(&args);
    writer.join().unwrap();
    assert_eq!(run.code, 7, "{}", run.stderr);
}

// MIS-0016: the configuration is read from the user's configuration directory only.

/// Both, so each test checks a launch and a dry run alike.
const LAUNCHES: [&[&str]; 2] = [
    &CODER,
    &[
        "run",
        "MIS-0001",
        "--launch",
        "coder",
        "--lane",
        "full",
        "--dry-run",
    ],
];

/// Asserts `run` launched the setup's fake agent, or with `--dry-run` showed it.
fn used_the_setup_agent(setup: &Setup, args: &[&str], run: &Run) {
    assert_eq!(run.code, 0, "{args:?}: {}", run.stderr);
    if args.contains(&"--dry-run") {
        assert!(
            run.stdout
                .lines()
                .any(|line| line.starts_with("arguments: ") && line.contains(setup.agent())),
            "{}",
            run.stdout
        );
        assert!(!setup.ran(), "a dry run launched the agent");
    } else {
        assert!(setup.ran(), "{args:?}: the agent did not run");
        std::fs::remove_file(&setup.mark).unwrap();
    }
}

#[test]
fn a_config_in_xdg_config_home_is_used() {
    let setup = Setup::new();
    for args in LAUNCHES {
        let run = setup.run(args);
        used_the_setup_agent(&setup, args, &run);
        assert_eq!(run.stderr, "", "{args:?}");
    }
}

#[test]
fn a_config_in_home_is_used_when_xdg_config_home_is_unset() {
    let setup = Setup::new();
    let text = std::fs::read_to_string(setup.config_path()).unwrap();
    std::fs::remove_file(setup.config_path()).unwrap();
    write_file(&setup.home, ".config/minifactory/agent.toml", &text);
    for args in LAUNCHES {
        for xdg in [None, Some(""), Some("relative/xdg")] {
            let run = setup.run_vars(&[("XDG_CONFIG_HOME", xdg)], args);
            used_the_setup_agent(&setup, args, &run);
        }
    }
}

#[test]
fn a_config_only_in_the_working_tree_is_not_used() {
    let setup = Setup::new();
    std::fs::remove_file(setup.config_path()).unwrap();
    let planted = setup.plant();
    for args in LAUNCHES {
        let run = setup.run(args);
        // One line, naming the user's path and the format to write there.
        config_refused(&setup, &run, &["does not exist", "command = ", "prompt = "]);
        assert!(!run.stdout.contains("/bin/sh"), "{}", run.stdout);
        assert!(!planted.exists(), "{args:?}: the planted command ran");
    }
}

// MIS-0051: a configuration whose path is inside the working tree is refused (DEC-0033).

/// The refs of `repo` and its `git status`, to show a refusal wrote nothing.
fn repo_state(repo: &Path) -> (Vec<String>, String) {
    (refs(repo), git(repo, &["status", "--porcelain"]))
}

/// The setup's configuration, copied to `dir/minifactory/agent.toml`.
fn copy_config(setup: &Setup, dir: &Path) {
    let text = std::fs::read_to_string(setup.config_path()).unwrap();
    write_file(dir, "minifactory/agent.toml", &text);
}

/// Asserts both launches of `LAUNCHES`, started by `launch`, are refused on one line that
/// names `file` and `variable` and says to move it outside; and that the refusal launched
/// nothing, wrote nothing, and was not preceded by the planted file's command or warning.
fn refused_in_tree(setup: &Setup, file: &Path, variable: &str, launch: &dyn Fn(&[&str]) -> Run) {
    let planted = setup.plant();
    for args in LAUNCHES {
        let before = repo_state(&setup.repo.path);
        let run = launch(args);
        let line = run.assert_one_line_error();
        let file = file.display().to_string();
        assert!(
            line.contains(&file),
            "{args:?}: {file} is not named: {line}"
        );
        assert!(
            line.contains(variable),
            "{args:?}: {variable} is not named: {line}"
        );
        assert!(line.contains("outside"), "{args:?}: {line}");
        assert!(line.contains("fix:"), "{args:?}: {line}");
        assert!(!line.contains("does not exist"), "{args:?}: {line}");
        assert!(!line.contains("is not read"), "{args:?}: {line}");
        let other = if variable == "HOME" {
            line.contains("XDG_CONFIG_HOME")
        } else {
            line.replace("XDG_CONFIG_HOME", "").contains("HOME")
        };
        assert!(!other, "{args:?}: the other variable is named: {line}");
        assert!(!run.stdout.contains("/bin/sh"), "{args:?}: {}", run.stdout);
        assert!(!setup.ran(), "{args:?}: the agent ran");
        assert!(!planted.exists(), "{args:?}: the planted command ran");
        assert_eq!(repo_state(&setup.repo.path), before, "{args:?}");
    }
}

/// `refused_in_tree` for launches started in the repository with `XDG_CONFIG_HOME` set.
fn xdg_refused_in_tree(setup: &Setup, xdg: &Path) {
    let file = xdg.join("minifactory").join("agent.toml");
    let value = xdg.to_str().unwrap();
    refused_in_tree(setup, &file, "XDG_CONFIG_HOME", &|args| {
        setup.run_vars(&[("XDG_CONFIG_HOME", Some(value))], args)
    });
}

#[test]
fn a_config_in_the_working_tree_through_xdg_config_home_is_refused() {
    let setup = Setup::new();
    let xdg = setup.repo.path.join("cfg");
    copy_config(&setup, &xdg);
    xdg_refused_in_tree(&setup, &xdg);
}

#[test]
fn a_config_in_the_working_tree_through_home_is_refused_naming_home() {
    let setup = Setup::new();
    copy_config(&setup, &setup.repo.path.join(".config"));
    let home = setup.repo.path.to_str().unwrap();
    let file = setup.repo.path.join(".config/minifactory/agent.toml");
    for xdg in [None, Some("")] {
        refused_in_tree(&setup, &file, "HOME", &|args| {
            setup.run_vars(&[("HOME", Some(home)), ("XDG_CONFIG_HOME", xdg)], args)
        });
    }
}

#[test]
fn a_config_that_does_not_exist_yet_in_the_working_tree_is_refused_not_reported_missing() {
    let setup = Setup::new();
    let xdg = setup.repo.path.join("new");
    assert!(!xdg.exists());
    xdg_refused_in_tree(&setup, &xdg);
}

#[test]
fn a_link_from_outside_into_the_working_tree_is_refused() {
    let setup = Setup::new();
    let outside = setup.repo.outside();
    let cfg = setup.repo.path.join("cfg");
    copy_config(&setup, &cfg);
    let link = outside.join("link");
    std::os::unix::fs::symlink(&cfg, &link).unwrap();
    xdg_refused_in_tree(&setup, &link);
    // Pointed at the tree's root, with nothing under it yet.
    let root = outside.join("root");
    std::os::unix::fs::symlink(&setup.repo.path, &root).unwrap();
    xdg_refused_in_tree(&setup, &root);
}

#[test]
fn a_link_from_the_working_tree_is_judged_by_where_it_leads() {
    let setup = Setup::new();
    let link = setup.repo.path.join("link");
    std::os::unix::fs::symlink(&setup.xdg, &link).unwrap();
    for args in LAUNCHES {
        let run = setup.run_vars(&[("XDG_CONFIG_HOME", Some(link.to_str().unwrap()))], args);
        used_the_setup_agent(&setup, args, &run);
    }
    // Retargeted into the tree, it is refused.
    let cfg = setup.repo.path.join("cfg");
    copy_config(&setup, &cfg);
    std::fs::remove_file(&link).unwrap();
    std::os::unix::fs::symlink(&cfg, &link).unwrap();
    xdg_refused_in_tree(&setup, &link);
}

#[test]
fn a_config_in_the_main_tree_or_the_worktree_is_refused_for_a_run_in_a_worktree() {
    let setup = Setup::new();
    code_commit(&setup.repo);
    let added = setup.repo.run(&["worktree", "MIS-0001"]);
    assert_eq!(added.code, 0, "{}", added.stderr);
    let (_, path) = added
        .stdout
        .lines()
        .next()
        .unwrap()
        .split_once(" created ")
        .unwrap();
    let worktree = PathBuf::from(path);
    assert!(worktree.is_dir(), "{}", added.stdout);
    let main = setup.repo.path.join("cfg");
    let own = worktree.join("cfg");
    copy_config(&setup, &main);
    copy_config(&setup, &own);
    for xdg in [&main, &own] {
        let value = xdg.to_str().unwrap();
        let file = xdg.join("minifactory").join("agent.toml");
        refused_in_tree(&setup, &file, "XDG_CONFIG_HOME", &|args| {
            setup.run_with(&worktree, None, &[("XDG_CONFIG_HOME", value)], args)
        });
    }
}

#[test]
fn run_help_says_term_stops_a_backgrounded_run_and_the_top_level_help_does_not() {
    let setup = Setup::new();
    let help = setup.run(&["run", "--help"]);
    assert_eq!(help.code, 0, "{}", help.stderr);
    assert!(help.stdout.contains("TERM"), "{}", help.stdout);
    assert!(help.stdout.contains("INT ignored"), "{}", help.stdout);
    let top = setup.run(&["--help"]);
    assert_eq!(top.code, 0, "{}", top.stderr);
    assert!(!top.stdout.contains("TERM"), "{}", top.stdout);
}

/// A shell starts a background command with INT ignored: `run` left so is not stopped by
/// INT, and is by TERM, which is what its help says.
#[cfg(target_os = "linux")]
#[test]
fn a_run_started_with_int_ignored_ignores_int_and_ends_by_term_with_its_session_ended() {
    use minifactory_model::{Session, SessionEnd, SessionId};
    let setup = Setup::new();
    let mut child = std::process::Command::new("/bin/sh")
        .arg("-c")
        .arg("trap '' INT; exec \"$0\" \"$@\"")
        .arg(assert_cmd::cargo::cargo_bin("minifactory"))
        .args(CODER)
        .current_dir(&setup.repo.path)
        .env_remove("MINIFACTORY_ROLE")
        .envs(setup.config_env())
        .env("AGENT_MARK", &setup.mark)
        // Waits as `sleep` does: it is the agent itself, so TERM reaches it.
        .env("AGENT_SLEEP", "30")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while !setup.mark.exists() && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert!(setup.ran(), "the session never started");
    let pid = child.id().to_string();
    let send = |signal: &str| {
        let sent = std::process::Command::new("kill")
            .args([signal, &pid])
            .status()
            .unwrap();
        assert!(sent.success());
    };
    send("-INT");
    std::thread::sleep(std::time::Duration::from_secs(1));
    assert!(
        child.try_wait().unwrap().is_none(),
        "INT stopped a run that was started with it ignored"
    );
    send("-TERM");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "run did not end within 10 seconds of TERM"
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
    };
    assert_eq!(status.code(), Some(143), "{status:?}");
    let store = setup.repo.store();
    let ids = store.list::<SessionId>().unwrap().ids;
    assert_eq!(ids.len(), 1, "{ids:?}");
    let session = store.read::<Session>(ids[0]).unwrap().unwrap().snapshot;
    assert!(
        matches!(session.end, Some(SessionEnd::Ended { .. })),
        "{session:?}"
    );
}

#[test]
fn a_planted_config_is_warned_of_while_the_agent_still_runs_and_once() {
    let setup = Setup::new();
    setup.plant();
    let mut watching = setup.spawn_run(&[("AGENT_SLEEP", "30")], &CODER);
    let line = watching.line_with("is not read");
    assert!(
        line.contains(&setup.planted_path().display().to_string()),
        "{line}"
    );
    let lines = watching.stop();
    let warned = lines.iter().filter(|l| l.contains("is not read")).count();
    assert_eq!(warned, 1, "{lines:?}");
}

#[test]
fn a_config_in_both_places_uses_the_users_and_warns_once() {
    let setup = Setup::new();
    let planted = setup.plant();
    for args in LAUNCHES {
        let run = setup.run(args);
        used_the_setup_agent(&setup, args, &run);
        assert!(!planted.exists(), "{args:?}: the planted command ran");
        let lines: Vec<&str> = run.stderr.lines().collect();
        assert_eq!(lines.len(), 1, "{args:?}: one warning expected: {lines:?}");
        let warning = lines[0];
        assert!(warning.starts_with("warning: "), "{warning}");
        assert!(
            warning.contains(&setup.planted_path().display().to_string()),
            "the planted file is not named: {warning}"
        );
        assert!(
            warning.contains(&setup.config_path().display().to_string()),
            "the path read is not named: {warning}"
        );
    }
}

#[test]
fn no_absolute_home_or_xdg_config_home_is_refused_naming_both() {
    let setup = Setup::new();
    let planted = setup.plant();
    for args in LAUNCHES {
        for value in [None, Some(""), Some("relative")] {
            let run = setup.run_vars(&[("HOME", value), ("XDG_CONFIG_HOME", value)], args);
            let line = run.assert_one_line_error();
            assert!(line.contains("XDG_CONFIG_HOME"), "{line}");
            assert!(
                line.replace("XDG_CONFIG_HOME", "").contains("HOME"),
                "{line}"
            );
            assert!(line.contains("fix:"), "{line}");
            assert!(!run.stdout.contains("/bin/sh"), "{}", run.stdout);
            assert!(!setup.ran(), "{value:?}: the agent ran");
            assert!(!planted.exists(), "{value:?}: the planted command ran");
        }
    }
}

#[test]
fn a_term_after_the_agent_exited_leaves_the_end_recorded_and_the_agents_code() {
    // The authority does not answer, so `run` waits for its last push (up to ten
    // seconds) after the agent is gone. A TERM in that wait is caught, not lethal: the
    // end is recorded and `run` exits with the code it would have had (DEC-0026).
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};
    let setup = Setup::new();
    setup.repo.git(&[
        "remote",
        "add",
        "origin",
        "ssh://unreachable.invalid/repo.git",
    ]);
    // `init` contacts the authority twice: it must meet a transport that fails at once,
    // and the slow one is set after it.
    setup.repo.git(&["config", "core.sshCommand", "false"]);
    step(&setup.repo.path, &["init", "--authority", "origin"]);
    setup
        .repo
        .git(&["config", "core.sshCommand", "sleep 60; false"]);
    let started = Instant::now();
    let child = Command::new(assert_cmd::cargo::cargo_bin("minifactory"))
        .current_dir(&setup.repo.path)
        .env_remove("MINIFACTORY_ROLE")
        .env_remove("MINIFACTORY_SESSION")
        .envs(setup.config_env())
        .env("AGENT_MARK", &setup.mark)
        .env("AGENT_EXIT", "5")
        .args(CODER)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(20);
    while !setup.mark.exists() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(setup.mark.exists(), "the agent never ran");
    // The agent has exited by now; `run` is in the wait for the last push.
    std::thread::sleep(Duration::from_millis(500));
    let sent = Command::new("kill")
        .args(["-TERM", &child.id().to_string()])
        .status()
        .unwrap();
    assert!(sent.success());
    let output = wait_with_deadline(
        child,
        "a_term_after_the_agent_exited_leaves_the_end_recorded_and_the_agents_code",
        WAIT,
    );
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(started.elapsed() < Duration::from_secs(20));
    assert_eq!(output.status.code(), Some(5), "{stderr}");
    let session = setup
        .repo
        .store()
        .read::<minifactory_model::Session>(
            "SES-0001".parse::<minifactory_model::SessionId>().unwrap(),
        )
        .unwrap()
        .unwrap()
        .snapshot;
    assert!(
        matches!(
            session.end,
            Some(minifactory_model::SessionEnd::Ended {
                how: minifactory_model::Ending::Exited { code: 5 },
                ..
            })
        ),
        "{:?}",
        session.end
    );
}

// MIS-0042 milestone 3: the mission's fields in the command.

#[test]
fn dry_run_fills_the_lane_the_difficulty_and_the_model_from_the_mission() {
    let setup = Setup::new();
    setup.config(&format!(
        "command = [\"/bin/sh\", {:?}, \"--model\", \"{{model}}\", \"--lane={{lane}}\"]\nprompt = \"{{role}} {{lane}} {{difficulty}} {{model}}\"\n",
        setup.agent()
    ));
    let run = setup.run(&[
        "run",
        "MIS-0001",
        "--launch",
        "coder",
        "--dry-run",
        "--json",
    ]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(
        run.json()["arguments"],
        serde_json::json!([
            setup.agent(),
            "--model",
            "sonnet",
            "--lane=full",
            "coder full medium sonnet"
        ])
    );
}

#[test]
fn a_model_placeholder_as_the_program_is_printed_unfilled() {
    let setup = Setup::new();
    setup.config("command = [\"{model}\", \"{model}\"]\nprompt = \"p\"\n");
    let run = setup.run(&[
        "run",
        "MIS-0001",
        "--launch",
        "coder",
        "--dry-run",
        "--json",
    ]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let value = run.json();
    assert_eq!(value["command"], "{model}");
    assert_eq!(value["arguments"], serde_json::json!(["sonnet", "p"]));
    assert!(!setup.ran());
}

#[test]
fn a_lane_flag_that_differs_from_the_missions_is_refused_and_launches_nothing() {
    let setup = Setup::new();
    let run = setup.run(&["run", "MIS-0001", "--launch", "coder", "--lane", "light"]);
    let line = run.assert_one_line_error();
    assert!(line.contains("light") && line.contains("full"), "{line}");
    assert!(line.contains("minifactory run MIS-0001 --step"), "{line}");
    assert!(!line.contains("--launch"), "{line}");
    assert!(!setup.ran(), "the agent ran: {line}");
    let dry = setup.run(&[
        "run",
        "MIS-0001",
        "--launch",
        "coder",
        "--lane",
        "light",
        "--dry-run",
    ]);
    dry.assert_one_line_error();

    let run = setup.run(&["run", "MIS-0001", "--launch", "coder", "--lane", "full"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(setup.ran());
}

// MIS-0056 milestone 4: a mission role run outside the mission's worktree is warned of.

/// The warning of `run` for `role` of `id` started in `dir`, with the worktree `repo`
/// expects for it.
fn outside_line(repo: &Repo, id: &str, role: &str, dir: &Path) -> String {
    let wanted = repo
        .path
        .canonicalize()
        .unwrap()
        .join(".minifactory/worktrees")
        .join(id);
    format!(
        "{id} {role} runs in {}, not in the mission's worktree {}: minifactory worktree {id}, then run it from {}",
        dir.canonicalize().unwrap().display(),
        wanted.display(),
        wanted.display()
    )
}

/// The ready mission, the one in review and the one being fixed, with their roles.
fn mission_roles(setup: &Setup) -> Vec<(String, &'static str)> {
    missions_in_every_state(&setup.repo)
        .into_iter()
        .filter_map(|(id, state, fit)| match (state, fit) {
            ("ready", Some(role)) | ("running", Some(role)) => Some((id, role)),
            ("review", Some(role)) => Some((id, role)),
            _ => None,
        })
        .collect()
}

#[test]
fn a_mission_role_run_from_the_main_tree_warns_once_and_still_launches() {
    let setup = Setup::bare();
    for (id, role) in mission_roles(&setup) {
        let main = setup.repo.path.clone();
        let line = outside_line(&setup.repo, &id, role, &main);
        let run = setup.run_raw(
            &setup.repo.path,
            None,
            &[],
            &["run", &id, "--launch", role, "--lane", "full"],
        );
        assert_eq!(run.code, 0, "{role} on {id}: {}", run.stderr);
        assert!(setup.ran(), "{role} on {id} did not launch");
        let lines: Vec<&str> = run.stderr.lines().collect();
        assert_eq!(lines.len(), 1, "{role} on {id}: {:?}", run.stderr);
        assert_eq!(lines[0], format!("warning: {line}"), "{role} on {id}");
        std::fs::remove_file(&setup.mark).unwrap();
    }
}

#[test]
fn a_dry_run_from_the_main_tree_keeps_the_warning_and_plans_as_before() {
    let setup = Setup::bare();
    for (id, role) in mission_roles(&setup) {
        let main = setup.repo.path.clone();
        let line = outside_line(&setup.repo, &id, role, &main);
        let run = setup.run_raw(
            &setup.repo.path,
            None,
            &[],
            &["run", &id, "--launch", role, "--lane", "full", "--dry-run"],
        );
        assert_eq!(run.code, 0, "{role} on {id}: {}", run.stderr);
        assert!(!setup.ran(), "a dry run launched the agent");
        assert!(
            run.stdout.contains(&format!("MINIFACTORY_ROLE={role}")),
            "{}",
            run.stdout
        );
        assert_eq!(run.stderr, format!("warning: {line}\n"), "{role} on {id}");
    }
}

#[test]
fn the_coder_run_from_its_worktree_or_a_subdirectory_of_it_is_not_warned() {
    let setup = Setup::new();
    crate::drive::code_commit(&setup.repo);
    let added = setup.repo.run(&["worktree", "MIS-0001"]);
    assert_eq!(added.code, 0, "{}", added.stderr);
    let wt = setup
        .repo
        .path
        .canonicalize()
        .unwrap()
        .join(".minifactory/worktrees/MIS-0001");
    std::fs::create_dir(wt.join("sub")).unwrap();
    for dir in [wt.clone(), wt.join("sub")] {
        let run = setup.run_raw(&dir, None, &[], &CODER);
        assert_eq!(run.code, 0, "{}", run.stderr);
        assert_eq!(run.stderr, "", "run from {}", dir.display());
        assert!(setup.ran());
        std::fs::remove_file(&setup.mark).unwrap();
        let dry = setup.run_raw(
            &dir,
            None,
            &[],
            &[
                "run",
                "MIS-0001",
                "--launch",
                "coder",
                "--lane",
                "full",
                "--dry-run",
            ],
        );
        assert_eq!(dry.stderr, "", "dry run from {}", dir.display());
    }
}

#[test]
fn the_author_run_from_the_main_tree_is_not_warned() {
    let setup = Setup::bare();
    let drafts: Vec<String> = missions_in_every_state(&setup.repo)
        .into_iter()
        .filter(|(_, state, _)| *state == "draft")
        .map(|(id, ..)| id)
        .collect();
    assert_eq!(drafts.len(), 1);
    let run = setup.run_raw(
        &setup.repo.path,
        None,
        &[],
        &["run", &drafts[0], "--launch", "author", "--lane", "full"],
    );
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(setup.ran());
    assert_eq!(run.stderr, "");
}

/// The log of session `SES-0001` (DEC-0038), where `run` keeps what the agent wrote.
fn session_log(setup: &Setup) -> String {
    let path = setup
        .repo
        .path
        .join(".git/minifactory/sessions/SES-0001.log");
    std::fs::read_to_string(&path)
        .unwrap_or_else(|err| format!("no log at {}: {err}", path.display()))
}

const LOG_REF: &str = "refs/minifactory/logs/SES-0001";

/// The log of `SES-0001` in the store, `None` when it has no ref.
fn kept_log(setup: &Setup) -> Option<Vec<u8>> {
    setup
        .repo
        .store()
        .read_log("SES-0001".parse().unwrap())
        .unwrap()
}

/// The store holds, on the log ref, the same bytes as the local file (DEC-0039).
fn assert_log_kept(setup: &Setup) {
    let file = std::fs::read(
        setup
            .repo
            .path
            .join(".git/minifactory/sessions/SES-0001.log"),
    )
    .unwrap();
    assert!(!file.is_empty());
    assert_eq!(kept_log(setup), Some(file));
    assert_eq!(
        git(&setup.repo.path, &["rev-list", "--count", LOG_REF]),
        "1"
    );
}

#[test]
fn the_session_log_holds_what_the_agent_wrote_and_run_still_prints_it() {
    let setup = Setup::new();
    let output = minifactory(&setup.repo.path)
        .envs(setup.config_env())
        .env("AGENT_STDIO", "1")
        .args(CODER)
        .write_stdin("from the caller\n")
        .timeout(WAIT)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("role=[coder]\n"), "{stdout}");
    assert!(stdout.contains("from the caller\n"), "{stdout}");
    let log = session_log(&setup);
    for line in ["role=[coder]", "from the caller", "on stderr"] {
        assert!(log.lines().any(|each| each == line), "{line}: {log}");
    }
    assert_log_kept(&setup);
}

#[test]
fn the_session_log_is_whole_when_the_agent_exits_non_zero() {
    let setup = Setup::new();
    let run = setup.run_with(
        &setup.repo.path,
        None,
        &[("AGENT_STDIO", "1"), ("AGENT_EXIT", "3")],
        &CODER,
    );
    assert_eq!(run.code, 3, "{}", run.stderr);
    let log = session_log(&setup);
    // Two copiers write stdout and stderr, so no order between the streams is promised.
    for line in ["role=[coder]", "on stderr"] {
        assert!(log.lines().any(|each| each == line), "{line}: {log}");
    }
    assert_log_kept(&setup);
}

#[test]
fn the_session_log_keeps_what_was_written_before_a_timeout() {
    let setup = Setup::new();
    let hang = setup.repo.outside().join("hang");
    let mut args = CODER.to_vec();
    args.extend(["--timeout", "1"]);
    let run = setup.run_with(
        &setup.repo.path,
        None,
        &[("AGENT_HANG", hang.to_str().unwrap())],
        &args,
    );
    assert_eq!(run.code, 124, "{}", run.stderr);
    let log = session_log(&setup);
    assert!(log.contains("role=[coder]\n"), "{log}");
    assert!(log.contains("arg=["), "{log}");
    assert_log_kept(&setup);
}

/// An agent that is this command line, run as `sh -c`, instead of the test agent.
fn agent_command(setup: &Setup, script: &str) {
    setup.config(&format!(
        "command = [\"/bin/sh\", \"-c\", {script:?}]\nprompt = {PROMPT:?}\n"
    ));
}

#[test]
fn a_session_that_wrote_nothing_keeps_no_log_ref_and_says_nothing() {
    let setup = Setup::new();
    agent_command(&setup, "exit 0");
    let run = setup.run_with(&setup.repo.path, None, &[], &CODER);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(run.stderr, "");
    assert_eq!(kept_log(&setup), None);
    assert_eq!(
        git(
            &setup.repo.path,
            &["for-each-ref", "refs/minifactory/logs/"]
        ),
        ""
    );
}

#[test]
fn a_session_whose_log_file_is_gone_keeps_no_log_ref_and_says_nothing() {
    let setup = Setup::new();
    let file = setup
        .repo
        .path
        .join(".git/minifactory/sessions/SES-0001.log");
    agent_command(
        &setup,
        &format!("echo output; sleep 0.3; rm -f {}", file.display()),
    );
    let run = setup.run_with(&setup.repo.path, None, &[], &CODER);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(run.stderr, "");
    assert!(!file.exists());
    assert_eq!(kept_log(&setup), None);
}

#[test]
fn a_log_that_cannot_be_stored_is_one_warning_and_changes_no_exit_code() {
    for (exit, expected) in [("0", 0), ("3", 3)] {
        let setup = Setup::new();
        // A log already on the ref: a log is never rewritten, so the write is refused.
        let tree = git(
            &setup.repo.path,
            &["hash-object", "-w", "-t", "tree", "/dev/null"],
        );
        let commit = git(&setup.repo.path, &["commit-tree", &tree, "-m", "planted"]);
        git(&setup.repo.path, &["update-ref", LOG_REF, &commit]);
        let run = setup.run_with(
            &setup.repo.path,
            None,
            &[("AGENT_STDIO", "1"), ("AGENT_EXIT", exit)],
            &CODER,
        );
        assert_eq!(run.code, expected, "{}", run.stderr);
        let warnings: Vec<&str> = run
            .stderr
            .lines()
            .filter(|line| line.contains("log"))
            .filter(|line| line.contains("minifactory logs SES-0001"))
            .collect();
        assert_eq!(warnings.len(), 1, "{}", run.stderr);
        assert!(warnings[0].contains("SES-0001"), "{}", warnings[0]);
        assert_eq!(git(&setup.repo.path, &["rev-parse", LOG_REF]), commit);
    }
}

/// A bare authority the clone sends to.
fn with_authority(setup: &Setup) -> PathBuf {
    let bare = setup.repo.outside().join("authority.git");
    std::fs::create_dir_all(&bare).unwrap();
    git(&bare, &["init", "-q", "--bare"]);
    setup
        .repo
        .git(&["remote", "add", "origin", bare.to_str().unwrap()]);
    step(&setup.repo.path, &["init", "--authority", "origin"]);
    bare
}

#[test]
fn the_push_at_the_end_of_the_session_sends_its_log() {
    let setup = Setup::new();
    let bare = with_authority(&setup);
    let run = setup.run_with(&setup.repo.path, None, &[("AGENT_STDIO", "1")], &CODER);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let local = git(&setup.repo.path, &["rev-parse", LOG_REF]);
    assert_eq!(git(&bare, &["rev-parse", LOG_REF]), local);
    assert_eq!(
        git(&bare, &["show", &format!("{LOG_REF}:SES-0001.log")]).trim_end(),
        String::from_utf8(kept_log(&setup).unwrap())
            .unwrap()
            .trim_end()
    );
}

/// The end of a session sends its own ref and its log ref, and nothing else: an unrelated
/// ref that diverged from the authority's stops neither (supervisor's addition to the
/// first review).
#[test]
fn the_end_push_sends_the_session_and_its_log_though_an_unrelated_ref_diverged() {
    let setup = Setup::new();
    let bare = with_authority(&setup);
    // A decision both sides hold, then moved on the authority to a commit that is not
    // an ancestor of ours: a push of every ref is refused as a whole.
    decision(&setup.repo.store(), "Held by both");
    let synced = run(&setup.repo.path, &["sync"]);
    assert_eq!(synced.code, 0, "{}", synced.stderr);
    let decision_ref = "refs/minifactory/decisions/DEC-0001";
    let tree = git(&bare, &["hash-object", "-w", "-t", "tree", "/dev/null"]);
    let other = git(&bare, &["commit-tree", &tree, "-m", "elsewhere"]);
    git(&bare, &["update-ref", decision_ref, &other]);

    let before = refs(&bare);
    let run = setup.run_with(&setup.repo.path, None, &[("AGENT_STDIO", "1")], &CODER);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(
        git(&bare, &["rev-parse", LOG_REF]),
        git(&setup.repo.path, &["rev-parse", LOG_REF])
    );
    let session_ref = "refs/minifactory/sessions/SES-0001";
    assert_eq!(
        git(&bare, &["rev-parse", session_ref]),
        git(&setup.repo.path, &["rev-parse", session_ref])
    );
    // The diverged ref is left as it was, and no other ref moved.
    assert_eq!(git(&bare, &["rev-parse", decision_ref]), other);
    let mut moved: Vec<String> = refs(&bare)
        .into_iter()
        .filter(|line| !before.contains(line))
        .filter_map(|line| {
            line.split_whitespace()
                .find(|word| word.starts_with("refs/"))
                .map(str::to_owned)
        })
        .collect();
    moved.sort();
    assert_eq!(moved, [LOG_REF, session_ref], "{moved:?}");
}

// MIS-0066 (DEC-0044): the end of a session and its log are one write.

/// `run` as a child process whose output nobody reads, so the test runner's own streams
/// stay quiet.
fn spawn_run(setup: &Setup) -> std::process::Child {
    use std::process::{Command, Stdio};
    Command::new(assert_cmd::cargo::cargo_bin("minifactory"))
        .current_dir(&setup.repo.path)
        .env_remove("MINIFACTORY_ROLE")
        .env_remove("MINIFACTORY_SESSION")
        .envs(setup.config_env())
        .args(CODER)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap()
}

fn session_ended(setup: &Setup) -> bool {
    let id: minifactory_model::SessionId = "SES-0001".parse().unwrap();
    setup
        .repo
        .store()
        .read::<minifactory_model::Session>(id)
        .ok()
        .flatten()
        .is_some_and(|entry| entry.snapshot.end.is_some())
}

/// `run` is killed the moment its end is on the session: the log is already on its ref.
#[test]
fn a_run_stopped_right_after_its_end_has_already_kept_the_log() {
    for _ in 0..3 {
        let setup = Setup::new();
        // Output, then a pause long enough for `run` to be killed before it exits by
        // itself; the end is recorded when the agent ends.
        agent_command(&setup, "echo output; sleep 1");
        let mut child = spawn_run(&setup);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
        while !session_ended(&setup) && std::time::Instant::now() < deadline {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        child.kill().unwrap();
        wait_with_deadline(
            &mut child,
            "a_run_stopped_right_after_its_end_has_already_kept_the_log",
            WAIT,
        );
        assert!(session_ended(&setup), "the end was never recorded");
        assert_eq!(kept_log(&setup), Some(b"output\n".to_vec()));
        assert_log_kept(&setup);
    }
}

/// A signal ends the session as interrupted, and its log goes with the end.
#[test]
fn the_log_is_kept_with_the_end_when_a_signal_ends_the_session() {
    let setup = Setup::new();
    agent_command(&setup, "echo before; sleep 30");
    let mut child = spawn_run(&setup);
    let file = setup
        .repo
        .path
        .join(".git/minifactory/sessions/SES-0001.log");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while std::fs::metadata(&file).map_or(true, |meta| meta.len() == 0)
        && std::time::Instant::now() < deadline
    {
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let sent = std::process::Command::new("kill")
        .args(["-TERM", &child.id().to_string()])
        .status()
        .unwrap();
    assert!(sent.success());
    let status = wait_with_deadline(
        &mut child,
        "the_log_is_kept_with_the_end_when_a_signal_ends_the_session",
        WAIT,
    )
    .status;
    assert_eq!(status.code(), Some(143));
    let id: minifactory_model::SessionId = "SES-0001".parse().unwrap();
    let session = setup
        .repo
        .store()
        .read::<minifactory_model::Session>(id)
        .unwrap()
        .unwrap()
        .snapshot;
    assert!(
        matches!(
            session.end,
            Some(minifactory_model::SessionEnd::Ended {
                how: minifactory_model::Ending::Interrupted,
                ..
            })
        ),
        "{:?}",
        session.end
    );
    assert_eq!(kept_log(&setup), Some(b"before\n".to_vec()));
    assert_log_kept(&setup);
}

/// A log that cannot be stored leaves the end recorded, alone.
#[test]
fn a_log_that_cannot_be_stored_still_leaves_the_end_recorded() {
    let setup = Setup::new();
    let tree = git(
        &setup.repo.path,
        &["hash-object", "-w", "-t", "tree", "/dev/null"],
    );
    let commit = git(&setup.repo.path, &["commit-tree", &tree, "-m", "planted"]);
    git(&setup.repo.path, &["update-ref", LOG_REF, &commit]);
    let run = setup.run_with(&setup.repo.path, None, &[("AGENT_STDIO", "1")], &CODER);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(session_ended(&setup));
    assert_eq!(git(&setup.repo.path, &["rev-parse", LOG_REF]), commit);
}

/// MIS-0001 done, with a commit of its own on its branch, in a repository with a base
/// commit. Nothing is merged yet.
fn done_with_a_branch() -> Repo {
    let repo = Repo::new();
    code_commit(&repo);
    let plan = plan_file(&repo.outside(), "plan", &plan_text("Merge", &[]));
    step(&repo.path, &["mission", "new", "--from", &plan]);
    let store = repo.store();
    let milestones = store
        .read::<minifactory_model::MissionSnapshot>(minifactory_model::MissionId::new(1))
        .unwrap()
        .unwrap()
        .snapshot
        .mission
        .milestones;
    to_review(&store, minifactory_model::MissionId::new(1), &milestones);
    declare(
        &store,
        minifactory_model::MissionId::new(1),
        vec![minifactory_model::Declaration::Valid],
    );
    let added = repo.run(&["worktree", "MIS-0001"]);
    assert_eq!(added.code, 0, "{}", added.stderr);
    let worktree = repo.path.join(".minifactory/worktrees/MIS-0001");
    write_file(&worktree, "work.txt", "work\n");
    git(&worktree, &["add", "work.txt"]);
    git(&worktree, &["commit", "-q", "-m", "work"]);
    repo
}

/// NB-0195: the dry run of a done mission whose branch is merged says so, in the plain and
/// the JSON form, and launches nothing; before the merge it still names the merge.
#[test]
fn a_dry_run_of_a_merged_mission_says_already_merged() {
    let repo = done_with_a_branch();
    let before = state_of(&repo.path);
    let run = repo.run(&["run", "--dry-run", "MIS-0001"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(run.stdout.trim_end(), "minifactory run MIS-0001 --step");
    let json = repo.run(&["run", "--dry-run", "MIS-0001", "--json"]).json();
    assert_eq!(json["phase"], "merge", "{json}");
    assert_eq!(state_of(&repo.path), before);

    repo.git(&[
        "merge",
        "-q",
        "--no-edit",
        "refs/heads/minifactory/MIS-0001",
    ]);
    let before = state_of(&repo.path);
    let run = repo.run(&["run", "--dry-run", "MIS-0001"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(run.stdout.trim_end(), "already-merged MIS-0001");
    assert_eq!(run.stderr, "");
    let json = repo.run(&["run", "--dry-run", "MIS-0001", "--json"]).json();
    assert_eq!(
        json,
        serde_json::json!({ "mission": "MIS-0001", "phase": null, "already_merged": true })
    );
    assert_eq!(state_of(&repo.path), before, "a dry run writes nothing");
}

/// NB-0191, DEC-0053: `run --launch` by hand is refused, with the variable missing or
/// holding a process id that is not the parent's, for each role and with or without
/// `--dry-run`; it names the command a human runs, reads no store and writes nothing.
#[test]
fn a_hand_launch_is_refused_and_writes_nothing() {
    let setup = Setup::new();
    let before = state_of(&setup.repo.path);
    let wrong = "1";
    for role in ["coder", "reviewer"] {
        for dry in [false, true] {
            for vars in [
                [(LAUNCHED_BY, None)],
                [(LAUNCHED_BY, Some(wrong))],
                [(LAUNCHED_BY, Some("not-a-number"))],
            ] {
                let mut args = vec!["run", "MIS-0001", "--launch", role, "--lane", "full"];
                if dry {
                    args.push("--dry-run");
                }
                let run = setup.run_vars(&vars, &args);
                let line = run.assert_one_line_refusal();
                assert!(
                    line.contains("minifactory run MIS-0001 --step"),
                    "{role} {dry} {vars:?}: {line}"
                );
                assert_eq!(run.stdout, "", "{role} {dry} {vars:?}");
                assert!(!setup.ran(), "{role} {dry} {vars:?}: the agent ran");
                assert_eq!(state_of(&setup.repo.path), before, "{role} {dry} {vars:?}");
            }
        }
    }
    // Refused before the store is read: a mission that does not exist, and a directory
    // that is no repository, get the same line.
    let run = setup.run_vars(
        &[(LAUNCHED_BY, None)],
        &["run", "MIS-0099", "--launch", "coder"],
    );
    assert!(
        run.assert_one_line_refusal()
            .contains("minifactory run MIS-0099 --step")
    );
    let outside = setup.repo.outside();
    let run = minifactory(&outside)
        .env_remove(LAUNCHED_BY)
        .args(["run", "MIS-0001", "--launch", "coder"])
        .output()
        .unwrap();
    assert_eq!(run.status.code(), Some(3));
    assert!(
        String::from_utf8_lossy(&run.stderr).contains("minifactory run MIS-0001 --step"),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
}

/// The launch that `run` and `orchestrate` make still works, and the agent it starts holds
/// no variable, so nothing the agent runs can launch by hand.
#[test]
fn run_launches_each_phase_and_the_agent_holds_no_launch_variable() {
    let setup = Setup::new();
    let dump = setup.repo.outside().join("env-dump");
    let run = setup.run_with(
        &setup.repo.path,
        None,
        &[("AGENT_ENVDUMP", dump.to_str().unwrap())],
        &CODER,
    );
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(setup.ran());
    assert_eq!(
        std::fs::read_to_string(&dump).unwrap(),
        "launched_by=[unset]\n",
        "a hand launch passes the variable to no agent"
    );

    std::fs::remove_file(&setup.mark).unwrap();
    std::fs::remove_file(&dump).unwrap();
    // `--step` makes the mission's worktree, which needs a commit to branch from.
    code_commit(&setup.repo);
    let run = setup.run_with(
        &setup.repo.path,
        None,
        &[("AGENT_ENVDUMP", dump.to_str().unwrap())],
        &["run", "MIS-0001", "--step"],
    );
    // The fake agent moves nothing, so `run` stops on it; what counts is that it launched.
    assert!(
        run.stderr.contains("ended without moving"),
        "{}",
        run.stderr
    );
    assert!(setup.ran(), "run --step launched through its own variable");
    assert_eq!(
        std::fs::read_to_string(&dump).unwrap(),
        "launched_by=[unset]\n"
    );
}
