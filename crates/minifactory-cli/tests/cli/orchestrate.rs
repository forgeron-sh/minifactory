//! MIS-0032 milestone 2: `minifactory orchestrate`, through the binary and a fake agent
//! (DEC-0021).

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};

use minifactory_model::{
    Ending, MissionId, MissionSnapshot, MissionState, Session, SessionEnd, SessionId,
};

use crate::common::*;
use crate::drive::code_commit;

const ROLES: [&str; 4] = ["author", "coder", "reviewer", "fixer"];
const CHECKS: &str = ".minifactory/checks.toml";

/// The fake agent. It logs its start and end with its role, its directory and the time,
/// then acts by role. `AGENT_CODER` is `all` (every milestone, then a commit), `none`,
/// `ask`, `half` (the first milestone's tests written, then it ends), `rest` (resumes
/// that first milestone and finishes the mission), `hang` (waits for an interrupt, touching `AGENT_TRAP`), `sleep`, `signal`
/// (ends by an interrupt of its own) or `corrupt` (points the mission's ref at a commit
/// of an empty tree, then exits 0). The reviewer
/// takes the first line of the file `AGENT_VERDICTS`, `valid` when it is empty. The
/// fixer handles the next fix item, one per round. It prints nothing of its own.
const AGENT: &str = r#"#!/bin/sh
export GIT_AUTHOR_NAME=agent GIT_AUTHOR_EMAIL=agent@localhost
export GIT_COMMITTER_NAME=agent GIT_COMMITTER_EMAIL=agent@localhost
role="$MINIFACTORY_ROLE"
# The session runs in the mission's worktree, named after it; a mission's two milestones
# are numbered after it (MIS-0001: MIL-0001 and MIL-0002, MIS-0002: MIL-0003 and MIL-0004).
mission=$(basename "$(pwd -P)")
n=$(printf '%s' "${mission#MIS-}" | sed 's/^0*\([0-9]\)/\1/')
first=$(printf 'MIL-%04d' $((2 * n - 1)))
second=$(printf 'MIL-%04d' $((2 * n)))
stamp() { printf '%s %s %s %s\n' "$1" "$role" "$(pwd -P)" "$(date +%s%N)" >> "$AGENT_LOG"; }
mf() { "$AGENT_BIN" "$@" >/dev/null; }
# A start time in clock ticks (field 22 of /proc/<pid>/stat), the one clock that dates a
# process that has not run a line of its own yet.
tick() { cut -d ' ' -f 22 "/proc/$1/stat"; }
# With AGENT_SIGNAL_ROLE and AGENT_SIGNAL set, a helper waits for this session's `run`
# (the parent) to be gone, then sends the signal to the whole process group at once. It
# sends it from a session of its own, so that it survives it and records, as `killed`,
# the start tick of a process forked once `kill` has returned.
arm() {
    [ "$AGENT_SIGNAL_ROLE" = "$1" ] || return 0
    parent=$PPID
    group=$(awk '{print $5}' /proc/$$/stat)
    (
        while kill -0 "$parent" 2>/dev/null; do :; done
        setsid sh -c '/bin/kill -s "$1" -- "-$2"; printf "killed %s\n" "$(cut -d " " -f 22 /proc/self/stat)" >> "$AGENT_STATE/ticks"' \
            killer "$AGENT_SIGNAL" "$group"
    ) >/dev/null 2>&1 &
}
main() {
    case "$role" in
    coder)
        arm coder
        # `AGENT_CODER_<n>` sets the coder of mission <n> alone.
        eval "mode=\${AGENT_CODER_$n:-\${AGENT_CODER:-all}}"
        # `gate` waits for the file `go` in AGENT_STATE, then does everything.
        if [ "$mode" = gate ]; then
            # Bounded at 60 s: a test that never opens the gate must not leave this running.
            waited=0
            while [ ! -e "$AGENT_STATE/go" ]; do
                [ "$waited" -ge 1200 ] && exit 99
                sleep 0.05
                waited=$((waited + 1))
            done
            mode=all
        fi
        # A coder that already did all of a mission is back for a merge round.
        if [ "$mode" = all ] && [ -e "$AGENT_STATE/coded_$mission" ]; then mode=merge; fi
        case "$mode" in
        none) ;;
        merge)
            item=$(head -n 1 "$AGENT_STATE/merge_fixes")
            tail -n +2 "$AGENT_STATE/merge_fixes" > "$AGENT_STATE/merge_fixes.tmp" && mv "$AGENT_STATE/merge_fixes.tmp" "$AGENT_STATE/merge_fixes"
            mf fix start "$item" || exit 100
            git merge --no-edit "$(cat "$AGENT_STATE/base")" >/dev/null 2>&1
            for f in $(git diff --name-only --diff-filter=U); do
                printf 'merged by the coder\n' > "$f"
                git add "$f"
            done
            if [ -f "$(git rev-parse --git-path MERGE_HEAD)" ]; then git commit -q --no-edit || exit 101; fi
            if [ -e "$AGENT_STATE/break" ]; then
                : > broken.flag
                git add broken.flag && git commit -q -m break || exit 103
            fi
            # With `move_base`, the base moves again while the round is worked.
            if [ -e "$AGENT_STATE/move_base" ]; then
                main=$(git worktree list --porcelain | head -n 1 | cut -d ' ' -f 2)
                printf 'moved %s\n' "$item" >> "$main/work.txt"
                git -C "$main" commit -q -a -m moved || exit 104
            fi
            mf fix done "$item" || exit 102
            ;;
        ask) mf question ask "Which name?" || exit 70 ;;
        asklong)
            long=$(printf 'which-name-%s ' 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20)
            mf question ask "$long" || exit 70 ;;
        half)
            mkdir -p tests
            printf 'test\n' > tests/a.rs
            git add tests && git commit -q --allow-empty -m tests || exit 84
            mf milestone start "$first" || exit 80
            mf milestone tests-written "$first" --files tests || exit 81
            ;;
        rest)
            printf '%s\n' "$first" >> work.txt
            mf milestone implementation-done "$first" --files . || exit 82
            mf milestone done "$first" || exit 83
            mf milestone start "$second" || exit 80
            git add tests && git commit -q --allow-empty -m tests || exit 84
            mf milestone tests-written "$second" --files tests || exit 81
            printf '%s\n' "$second" >> work.txt
            mf milestone implementation-done "$second" --files . || exit 82
            mf milestone done "$second" || exit 83
            git add tests work.txt && git commit -q -m work || exit 84
            ;;
        sleep) sleep 300 ;;
        signal) kill -INT $$ ;;
        corrupt)
            tree=$(git mktree < /dev/null) || exit 85
            commit=$(git commit-tree "$tree" -m "not an entity") || exit 86
            git update-ref "refs/minifactory/missions/$mission" "$commit" || exit 87
            ;;
        hang)
            sleep 300 &
            # A graceful stop takes a moment, as a real agent's does: `run` reads the
            # interrupt it caught only while the agent still runs.
            # It records the signal it got, INT from a terminal or the TERM that the
            # orchestrator passes on when it is signalled alone.
            trap 'printf got > "$AGENT_STATE/got"; kill "$!"; sleep 1; exit 9' INT TERM
            : > "$AGENT_TRAP"
            wait
            ;;
        all)
            mkdir -p tests
            printf 'test\n' > tests/a.rs
            git add tests && git commit -q --allow-empty -m tests || exit 84
            for m in $first $second; do
                mf milestone start "$m" || exit 80
                mf milestone tests-written "$m" --files tests || exit 81
                printf '%s\n' "$m" >> work.txt
                mf milestone implementation-done "$m" --files . || exit 82
                mf milestone done "$m" || exit 83
            done
            git add tests work.txt && git commit -q -m work || exit 84
            : > "$AGENT_STATE/coded_$mission"
            ;;
        esac
        ;;
    reviewer)
        arm reviewer
        v=$(head -n 1 "$AGENT_VERDICTS")
        tail -n +2 "$AGENT_VERDICTS" > "$AGENT_VERDICTS.tmp" && mv "$AGENT_VERDICTS.tmp" "$AGENT_VERDICTS"
        if [ "$v" = notvalid ]; then
            mf review not-valid "$mission" --finding "fix this" || exit 90
        else
            mf review valid "$mission" || exit 91
        fi
        ;;
    fixer)
        n=$(cat "$AGENT_STATE/fixes" 2>/dev/null || echo 0)
        n=$((n + 1))
        printf '%s' "$n" > "$AGENT_STATE/fixes"
        id=$(printf 'FIX-%04d' "$n")
        mf fix start "$id" || exit 100
        printf 'fix %s\n' "$n" >> work.txt
        git add work.txt && git commit -q -m fix || exit 101
        mf fix done "$id" || exit 102
        ;;
    esac
}
stamp start
if [ -n "$AGENT_ARGS" ]; then printf '%s %s %s\n' "$role" "$1" "$2" >> "$AGENT_ARGS"; fi
printf 'run %s\n' "$(tick "$PPID")" >> "$AGENT_STATE/ticks"
main
code=$?
stamp end
exit "$code"
"#;

pub(crate) struct Fx {
    pub(crate) repo: Repo,
    pub(crate) xdg: PathBuf,
    pub(crate) home: PathBuf,
    pub(crate) state: PathBuf,
}

/// `[[check]]` running `script` through `sh -c`.
pub(crate) fn check(name: &str, script: &str) -> String {
    format!("[[check]]\nname = {name:?}\ncommand = [\"sh\", \"-c\", {script:?}]\n")
}

pub(crate) fn passing() -> String {
    check("fine", "echo all good")
}

impl Fx {
    /// A repository with a commit and the checks on its base, MIS-0001 ready when
    /// `ready`, and the agent configured outside it.
    pub(crate) fn with(checks: &str, ready: bool) -> Self {
        let repo = Repo::new();
        code_commit(&repo);
        write_file(&repo.path, CHECKS, checks);
        repo.git(&["add", "-f", CHECKS]);
        repo.git(&["commit", "-q", "-m", "checks"]);
        let outside = repo.outside();
        let xdg = outside.join("xdg");
        let home = outside.join("home");
        let state = outside.join("state");
        for dir in [&xdg, &home, &state] {
            std::fs::create_dir_all(dir).unwrap();
        }
        let agent = outside.join("agent.sh");
        std::fs::write(&agent, AGENT).unwrap();
        write_file(
            &xdg,
            "minifactory/agent.toml",
            &format!(
                "command = [\"/bin/sh\", {:?}]\nprompt = \"You are the {{role}} of {{mission}}.\"\n",
                agent.to_str().unwrap()
            ),
        );
        let plan = plan_file(&outside, "plan", &plan_text("Orchestrated", &[]));
        step(&repo.path, &["mission", "new", "--from", &plan]);
        if ready {
            step(&repo.path, &["mission", "ready", "MIS-0001"]);
        }
        std::fs::write(state.join("verdicts"), "").unwrap();
        Self {
            repo,
            xdg,
            home,
            state,
        }
    }

    pub(crate) fn new() -> Self {
        Self::with(&passing(), true)
    }

    /// The verdicts the reviewer gives in turn, `valid` once they are used.
    pub(crate) fn verdicts(&self, verdicts: &[&str]) {
        let mut text = verdicts.join("\n");
        text.push('\n');
        std::fs::write(self.state.join("verdicts"), text).unwrap();
    }

    fn log_path(&self) -> PathBuf {
        self.state.join("log")
    }

    /// The environment of the orchestrator and so of every session it launches.
    pub(crate) fn envs(&self) -> Vec<(&'static str, PathBuf)> {
        vec![
            ("HOME", self.home.clone()),
            ("XDG_CONFIG_HOME", self.xdg.clone()),
            ("AGENT_BIN", assert_cmd::cargo::cargo_bin("minifactory")),
            ("AGENT_LOG", self.log_path()),
            ("AGENT_STATE", self.state.clone()),
            ("AGENT_VERDICTS", self.state.join("verdicts")),
            ("AGENT_TRAP", self.state.join("trap")),
        ]
    }

    pub(crate) fn run_mission(&self, extra: &[(&str, &str)], args: &[&str]) -> Run {
        let mut command = minifactory(&self.repo.path);
        command.envs(self.envs());
        command.envs(extra.iter().copied());
        command.arg("run").arg("MIS-0001").args(args);
        let output = command.timeout(WAIT).output().unwrap();
        Run {
            code: output.status.code().unwrap_or(-1),
            stdout: String::from_utf8(output.stdout).unwrap(),
            stderr: String::from_utf8(output.stderr).unwrap(),
        }
    }

    /// `minifactory run` with `ids` and options as given, in the environment of the run.
    pub(crate) fn run_mission_ids(&self, args: &[&str]) -> Run {
        self.run_mission_ids_with(&[], args)
    }

    pub(crate) fn run_mission_ids_with(&self, extra: &[(&str, &str)], args: &[&str]) -> Run {
        let mut command = minifactory(&self.repo.path);
        command.envs(self.envs());
        command.envs(extra.iter().copied());
        command.arg("run").args(args);
        let output = command.timeout(WAIT).output().unwrap();
        Run {
            code: output.status.code().unwrap_or(-1),
            stdout: String::from_utf8(output.stdout).unwrap(),
            stderr: String::from_utf8(output.stderr).unwrap(),
        }
    }

    /// The `start` and `end` lines the agent logged: role, directory, nanoseconds.
    pub(crate) fn log(&self) -> Vec<(String, String, String, u128)> {
        let text = std::fs::read_to_string(self.log_path()).unwrap_or_default();
        text.lines()
            .map(|line| {
                let mut words = line.split(' ');
                let what = words.next().unwrap().to_owned();
                let role = words.next().unwrap().to_owned();
                let dir = words.next().unwrap().to_owned();
                let at = words.next().unwrap().parse().unwrap();
                (what, role, dir, at)
            })
            .collect()
    }

    /// The start tick of a process forked once the helper's `kill` had returned, and the
    /// start tick of each session's `run`. The helper outlives the orchestrator, so its
    /// line is waited for.
    fn ticks(&self) -> (u64, Vec<u64>) {
        let path = self.state.join("ticks");
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let text = std::fs::read_to_string(&path).unwrap_or_default();
            let mut killed = None;
            let mut runs = Vec::new();
            for line in text.lines() {
                let (what, tick) = line.split_once(' ').unwrap();
                let tick = tick.trim().parse().unwrap();
                match what {
                    "killed" => killed = Some(tick),
                    "run" => runs.push(tick),
                    other => panic!("unknown tick line {other:?}"),
                }
            }
            if let Some(killed) = killed {
                return (killed, runs);
            }
            assert!(
                Instant::now() < deadline,
                "the helper never recorded its kill"
            );
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// The roles launched, in order.
    pub(crate) fn launched(&self) -> Vec<String> {
        self.log()
            .into_iter()
            .filter(|(what, ..)| what == "start")
            .map(|(_, role, ..)| role)
            .collect()
    }

    pub(crate) fn mission(&self) -> MissionSnapshot {
        self.repo
            .store()
            .read::<MissionSnapshot>(MissionId::new(1))
            .unwrap()
            .unwrap()
            .snapshot
    }

    pub(crate) fn sessions(&self) -> Vec<Session> {
        let store = self.repo.store();
        store
            .list::<SessionId>()
            .unwrap()
            .ids
            .into_iter()
            .map(|id| store.read::<Session>(id).unwrap().unwrap().snapshot)
            .collect()
    }

    pub(crate) fn base_tip(&self) -> String {
        self.repo.git(&["rev-parse", "HEAD"])
    }

    pub(crate) fn worktree(&self) -> PathBuf {
        self.repo
            .path
            .canonicalize()
            .unwrap()
            .join(".minifactory/worktrees/MIS-0001")
    }
}

/// One line of `stdout` that holds every word of `words`.
fn line_with<'a>(run: &'a Run, words: &[&str]) -> &'a str {
    run.stdout
        .lines()
        .find(|line| words.iter().all(|word| line.contains(word)))
        .unwrap_or_else(|| panic!("no line with {words:?} in {}{}", run.stdout, run.stderr))
}

/// A stop: exit 1, its line on stdout and the failure on one line of stderr, both
/// holding the reason and the command that goes on.
fn assert_stop(run: &Run, reason: &str, next: &str) {
    assert_eq!(run.code, 1, "{}{}", run.stdout, run.stderr);
    let line = line_with(run, &["stopped", reason]);
    assert!(line.starts_with("stopped "), "{line}");
    let after = line_with(run, &["next", next]);
    assert!(after.starts_with("next "), "{after}");
    // The last line: `run` may have said why its own session failed just before.
    let error = run.stderr.trim_end().lines().last().unwrap_or_default();
    assert!(error.starts_with("minifactory: run"), "{error}");
    assert!(error.contains(reason), "{error}");
    assert!(error.contains(next), "{error}");
}

fn assert_merged(fx: &Fx, run: &Run) {
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    assert_eq!(run.stderr, "");
    assert_eq!(fx.mission().state, MissionState::Done);
    assert_eq!(
        fx.repo.git(&["log", "-1", "--format=%s"]),
        format!(
            "Merge MIS-0001 into {}",
            fx.repo.git(&["symbolic-ref", "--short", "HEAD"])
        )
    );
}

#[test]
fn a_ready_mission_is_carried_to_its_merge() {
    let fx = Fx::new();
    let before = fx.base_tip();
    let run = fx.run_mission(&[], &[]);
    assert_merged(&fx, &run);
    assert_ne!(fx.base_tip(), before, "the base did not advance");
    assert_eq!(fx.launched(), ["coder", "reviewer"]);
    // The coder's work is in the base.
    assert_eq!(
        std::fs::read_to_string(fx.repo.path.join("work.txt")).unwrap(),
        "MIL-0001\nMIL-0002\n"
    );
    let lines: Vec<&str> = run.stdout.lines().collect();
    assert_eq!(lines.len(), 3, "{}", run.stdout);
    assert!(
        lines[0].starts_with("phase coder SES-0001 exited 0 "),
        "{}",
        lines[0]
    );
    assert!(
        lines[1].starts_with("phase reviewer SES-0002 exited 0 "),
        "{}",
        lines[1]
    );
    assert!(lines[0].ends_with('s'), "{}", lines[0]);
    assert!(lines[2].starts_with("merged MIS-0001 into"), "{}", lines[2]);
    assert!(lines[2].contains(&fx.base_tip()), "{}", lines[2]);
}

#[test]
fn with_json_it_prints_one_value() {
    let fx = Fx::new();
    let run = fx.run_mission(&[], &["--json"]);
    assert_merged(&fx, &run);
    let json = run.json();
    assert_eq!(json["mission"], "MIS-0001");
    assert_eq!(json["merged"], true);
    assert_eq!(json["stop"], serde_json::Value::Null);
    assert_eq!(json["steps"].as_array().unwrap().len(), 3, "{json}");
    assert!(json.get("error").is_none(), "{json}");
}

#[test]
fn a_not_valid_review_leads_to_a_fixer_then_a_second_review() {
    let fx = Fx::new();
    fx.verdicts(&["notvalid", "valid"]);
    let run = fx.run_mission(&[], &[]);
    assert_merged(&fx, &run);
    assert_eq!(fx.launched(), ["coder", "reviewer", "fixer", "reviewer"]);
    assert_eq!(fx.mission().round, 1);
    assert_eq!(
        std::fs::read_to_string(fx.repo.path.join("work.txt")).unwrap(),
        "MIL-0001\nMIL-0002\nfix 1\n"
    );
}

/// MIS-0090 milestone 3: each session `orchestrate` launches, through `run --launch`, is
/// created with one drive of scope `session` that names it (DEC-0052).
#[test]
fn each_session_the_orchestrator_launches_has_exactly_one_drive_naming_it() {
    let fx = Fx::new();
    fx.verdicts(&["notvalid", "valid"]);
    let run = fx.run_mission(&[], &[]);
    assert_merged(&fx, &run);
    let sessions = fx.sessions();
    assert_eq!(
        sessions
            .iter()
            .map(|session| session.role)
            .collect::<Vec<_>>(),
        [
            minifactory_model::Role::Coder,
            minifactory_model::Role::Reviewer,
            minifactory_model::Role::Fixer,
            minifactory_model::Role::Reviewer,
        ]
    );
    let store = fx.repo.store();
    let drives: Vec<minifactory_model::Drive> = store
        .list::<minifactory_model::DriveId>()
        .unwrap()
        .ids
        .into_iter()
        .map(|id| {
            store
                .read::<minifactory_model::Drive>(id)
                .unwrap()
                .unwrap()
                .snapshot
        })
        .filter(|drive| drive.scope == minifactory_model::Scope::Session)
        .collect();
    assert_eq!(drives.len(), sessions.len(), "{drives:?}");
    for session in &sessions {
        let own: Vec<&minifactory_model::Drive> = drives
            .iter()
            .filter(|drive| drive.session == Some(session.id))
            .collect();
        assert_eq!(own.len(), 1, "{}: {drives:?}", session.id);
        assert_eq!(own[0].writers, vec![session.role], "{}", session.id);
        assert_eq!(own[0].name, session.id.to_string());
    }
    assert_eq!(
        store.session_drives(MissionId::new(1)).unwrap().len(),
        sessions.len()
    );
}

/// MIS-0042: the difficulty and the model each role gets reach the agent's command through
/// `run`, with no change to the orchestrator.
#[test]
fn every_session_gets_the_missions_difficulty_and_the_model_of_its_role_and_round() {
    let fx = Fx::new();
    fx.verdicts(&["notvalid", "notvalid", "notvalid", "valid"]);
    let agent = fx.repo.outside().join("agent.sh");
    write_file(
        &fx.xdg,
        "minifactory/agent.toml",
        &format!(
            "command = [\"/bin/sh\", {:?}, \"{{difficulty}}\", \"{{model}}\"]\nprompt = \"You are the {{role}} of {{mission}}.\"\n\n[models]\nreviewer = {{ low = \"r-low\", medium = \"r-medium\", high = \"r-high\" }}\nfixer = \"f-model\"\n",
            agent.to_str().unwrap()
        ),
    );
    let args = fx.state.join("args");
    let run = fx.run_mission(&[("AGENT_ARGS", args.to_str().unwrap())], &[]);
    assert_merged(&fx, &run);
    let seen = std::fs::read_to_string(&args).unwrap();
    assert_eq!(
        seen.lines().collect::<Vec<_>>(),
        [
            "coder medium sonnet",
            "reviewer medium r-medium",
            "fixer medium sonnet",
            "reviewer medium r-medium",
            "fixer medium sonnet",
            "reviewer medium r-medium",
            "fixer medium f-model",
            "reviewer medium r-medium",
        ]
    );
}

#[test]
fn a_reviewer_that_refuses_every_round_ends_in_problem() {
    let fx = Fx::new();
    fx.verdicts(&["notvalid", "notvalid", "notvalid", "notvalid"]);
    let before = fx.base_tip();
    let run = fx.run_mission(&[], &[]);
    assert_stop(
        &run,
        "a human decides",
        "minifactory mission resolve MIS-0001",
    );
    assert_eq!(fx.mission().state, MissionState::Problem);
    // The coder, four reviews and the three fixers of the three rounds.
    assert_eq!(
        fx.launched(),
        [
            "coder", "reviewer", "fixer", "reviewer", "fixer", "reviewer", "fixer", "reviewer"
        ]
    );
    assert_eq!(fx.base_tip(), before);
}

#[test]
fn a_coder_that_does_nothing_stops_the_run() {
    let fx = Fx::new();
    let run = fx.run_mission(&[("AGENT_CODER", "none")], &[]);
    assert_stop(
        &run,
        "the coder ended without moving the mission",
        "minifactory show MIS-0001",
    );
    assert_eq!(fx.launched(), ["coder"]);
    assert_eq!(fx.sessions().len(), 1);
    assert_eq!(fx.mission().state, MissionState::Ready);
}

#[test]
fn a_coder_that_ended_mid_way_is_resumed_by_the_next_run_only() {
    let fx = Fx::new();
    let run = fx.run_mission(&[("AGENT_CODER", "half")], &[]);
    assert_stop(
        &run,
        "the coder ended with milestones under way",
        "minifactory show MIS-0001",
    );
    assert_eq!(fx.launched(), ["coder"]);
    assert_eq!(fx.mission().state, MissionState::Running);

    let run = fx.run_mission(&[("AGENT_CODER", "rest")], &[]);
    assert_merged(&fx, &run);
    assert_eq!(fx.launched(), ["coder", "coder", "reviewer"]);
}

#[test]
fn a_coder_that_asks_stops_the_run_naming_the_question() {
    let fx = Fx::new();
    let run = fx.run_mission(&[("AGENT_CODER", "ask")], &[]);
    assert_stop(&run, "QST-0001", "minifactory answer QST-0001");
    assert!(run.stdout.contains("Which name?"), "{}", run.stdout);
    assert_eq!(fx.launched(), ["coder"]);
    assert_eq!(fx.sessions().len(), 1);
    assert_eq!(
        fx.sessions()[0].end.map(|end| matches!(
            end,
            SessionEnd::Ended {
                how: Ending::Waiting,
                ..
            }
        )),
        Some(true)
    );
}

#[test]
fn an_interrupt_stops_the_session_and_the_run() {
    use std::os::unix::process::CommandExt;
    let fx = Fx::new();
    let trap = fx.state.join("trap");
    let mut command = std::process::Command::new(assert_cmd::cargo::cargo_bin("minifactory"));
    command
        .current_dir(&fx.repo.path)
        .env_remove("MINIFACTORY_ROLE")
        .env_remove("MINIFACTORY_SESSION")
        .envs(fx.envs())
        .env("AGENT_CODER", "hang")
        .args(["run", "MIS-0001"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        // Its own group, as a foreground program of a terminal has: the interrupt then
        // reaches the orchestrator, `run` and the agent together, and no one else.
        .process_group(0);
    let child = command.spawn().unwrap();
    let deadline = Instant::now() + Duration::from_secs(30);
    while !trap.exists() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(trap.exists(), "the session never started");
    let group = format!("-{}", child.id());
    let sent = std::process::Command::new("kill")
        .args(["-INT", "--", &group])
        .status()
        .unwrap();
    assert!(sent.success());
    let output = wait_with_deadline(child, "an_interrupt_stops_the_session_and_the_run", WAIT);
    let run = Run {
        code: output.status.code().unwrap_or(-1),
        stdout: String::from_utf8(output.stdout).unwrap(),
        stderr: String::from_utf8(output.stderr).unwrap(),
    };
    assert_stop(&run, "interrupted", "minifactory run MIS-0001");
    line_with(&run, &["coder", "interrupted"]);
    assert_eq!(fx.sessions().len(), 1);
    assert_eq!(
        fx.sessions()[0].end.map(|end| matches!(
            end,
            SessionEnd::Ended {
                how: Ending::Interrupted,
                ..
            }
        )),
        Some(true)
    );
    // No reviewer, and the mission was not moved.
    assert_eq!(fx.launched(), ["coder"]);
    assert_eq!(fx.mission().state, MissionState::Ready);
}

#[test]
fn an_agent_ended_by_an_interrupt_stops_the_run_even_if_run_missed_it() {
    // Killed by INT at once, before `run` polls: recorded as exited 130, not interrupted.
    let fx = Fx::new();
    let run = fx.run_mission(&[("AGENT_CODER", "signal")], &[]);
    assert_stop(&run, "interrupted", "minifactory run MIS-0001");
    assert_eq!(fx.launched(), ["coder"]);
    assert_eq!(fx.sessions().len(), 1);
}

#[test]
fn a_signal_sent_to_the_orchestrator_alone_reaches_the_agent_and_launches_nothing_after() {
    // To its pid only, as `kill <pid>` does: the session's `run` and its agent are not in
    // the signal's way, so the orchestrator has to pass it on (DEC-0026).
    for signal in ["INT", "TERM", "HUP"] {
        let fx = Fx::new();
        let trap = fx.state.join("trap");
        let child = std::process::Command::new(assert_cmd::cargo::cargo_bin("minifactory"))
            .current_dir(&fx.repo.path)
            .env_remove("MINIFACTORY_ROLE")
            .env_remove("MINIFACTORY_SESSION")
            .envs(fx.envs())
            .env("AGENT_CODER", "hang")
            .args(["run", "MIS-0001"])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(30);
        while !trap.exists() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(trap.exists(), "{signal}: the session never started");
        let sent = std::process::Command::new("kill")
            .args([format!("-{signal}"), child.id().to_string()])
            .status()
            .unwrap();
        assert!(sent.success());
        let output = wait_with_deadline(
            child,
            "a_signal_sent_to_the_orchestrator_alone_reaches_the_agent_and_launches_nothing_after",
            WAIT,
        );
        let run = Run {
            code: output.status.code().unwrap_or(-1),
            stdout: String::from_utf8(output.stdout).unwrap(),
            stderr: String::from_utf8(output.stderr).unwrap(),
        };
        assert_stop(&run, "interrupted", "minifactory run MIS-0001");
        assert!(
            fx.state.join("got").exists(),
            "{signal}: the agent never got the signal"
        );
        assert_eq!(fx.launched(), ["coder"], "{signal}");
        assert_eq!(fx.mission().state, MissionState::Ready, "{signal}");
    }
}

#[test]
fn one_ctrl_c_on_the_orchestrator_leaves_the_coders_session_ended_every_time() {
    // The terminal's INT reaches the orchestrator, `run` and the agent together; the agent
    // dies of it at once, and the TERM the orchestrator passes on lands in `run` while it
    // writes the session's end (DEC-0016, DEC-0026: a write under way finishes).
    use std::os::unix::process::CommandExt;
    let mut missing = Vec::new();
    for round in 0..20 {
        let fx = Fx::new();
        let child = std::process::Command::new(assert_cmd::cargo::cargo_bin("minifactory"))
            .current_dir(&fx.repo.path)
            .env_remove("MINIFACTORY_ROLE")
            .env_remove("MINIFACTORY_SESSION")
            .envs(fx.envs())
            .env("AGENT_CODER", "sleep")
            .args(["run", "MIS-0001"])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .process_group(0)
            .spawn()
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(30);
        while fx.launched().is_empty() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(20));
        }
        std::thread::sleep(Duration::from_millis(300));
        let group = format!("-{}", child.id());
        let sent = std::process::Command::new("kill")
            .args(["-INT", "--", &group])
            .status()
            .unwrap();
        assert!(sent.success());
        wait_with_deadline(
            child,
            "one_ctrl_c_on_the_orchestrator_leaves_the_coders_session_ended_every_time",
            WAIT,
        );
        let sessions = fx.sessions();
        if sessions.is_empty() || sessions.iter().any(|session| session.end.is_none()) {
            missing.push(round);
        }
    }
    assert!(
        missing.is_empty(),
        "the coder's session had no end recorded in rounds {missing:?}"
    );
}

/// `orchestrate` in a process group of its own, as a terminal's foreground program is.
fn in_a_group(fx: &Fx, envs: &[(&str, &str)]) -> Run {
    use std::os::unix::process::CommandExt;
    let output = output_with_deadline(
        std::process::Command::new(assert_cmd::cargo::cargo_bin("minifactory"))
            .current_dir(&fx.repo.path)
            .env_remove("MINIFACTORY_ROLE")
            .env_remove("MINIFACTORY_SESSION")
            .envs(fx.envs())
            .envs(envs.iter().copied())
            .args(["run", "MIS-0001"])
            .process_group(0),
        "in_a_group",
        WAIT,
    );
    Run {
        code: output.status.code().unwrap_or(-1),
        stdout: String::from_utf8(output.stdout).unwrap(),
        stderr: String::from_utf8(output.stderr).unwrap(),
    }
}

#[test]
fn a_signal_after_a_session_has_ended_launches_nothing_and_merges_nothing() {
    // Sent at once when the coder's `run` is gone: the orchestrator is then between two
    // steps, making the next worktree or starting the next `run`, where only a handler of
    // its own sees it. Whichever instant it lands in (the helper may be late under load,
    // and `git` or the new `run` may die of it), the run ends in the same stop, and
    // nothing it launched after the check is a merge. The reviewer's case is not kept: a
    // signal that lands once `merge::run` has started is not the orchestrator's to stop.
    for signal in ["INT", "TERM", "HUP"] {
        let fx = Fx::new();
        let before = fx.base_tip();
        let run = in_a_group(
            &fx,
            &[("AGENT_SIGNAL_ROLE", "coder"), ("AGENT_SIGNAL", signal)],
        );
        let what = format!("{signal} after the coder");
        assert_stop(&run, "interrupted", "minifactory run MIS-0001");
        assert!(!run.stdout.contains("merged"), "{what}: {}", run.stdout);
        assert_eq!(fx.base_tip(), before, "{what}: the base moved");
        // The coder, and at most the reviewer when the helper was late.
        let launched = fx.launched();
        assert!(
            ["coder", "reviewer"]
                .starts_with(&launched.iter().map(String::as_str).collect::<Vec<_>>())
                && !launched.is_empty(),
            "{what}: {launched:?}"
        );
        if launched == ["coder"] {
            assert_eq!(fx.mission().state, MissionState::Review, "{what}");
        }
        // No `run` forked after the signal was delivered. Ticks are 10 ms apart, so an
        // equal tick may be either side and passes.
        let (killed, runs) = fx.ticks();
        for run in &runs {
            assert!(
                *run <= killed,
                "{what}: a run started at tick {run}, after the kill at {killed} ({runs:?}, {launched:?})"
            );
        }
    }
}

#[test]
fn a_failing_check_stops_the_merge_and_leaves_the_base() {
    let fx = Fx::with(&check("boom", "echo broken; exit 3"), true);
    let before = fx.base_tip();
    let run = fx.run_mission(&[], &[]);
    assert_stop(&run, "boom", "minifactory run MIS-0001");
    assert_eq!(fx.base_tip(), before, "the base moved");
    // `run` records the hold as the queue does (DEC-0042, NB-0208).
    let mission = fx.mission();
    assert_eq!(mission.state, MissionState::Held);
    let hold = mission.held.expect("a hold");
    assert_eq!(hold.from, MissionState::Done);
    assert!(hold.reason.contains("boom"), "{}", hold.reason);
    assert!(
        hold.next.contains("minifactory run MIS-0001"),
        "{}",
        hold.next
    );
    assert_eq!(fx.launched(), ["coder", "reviewer"]);
}

#[test]
fn a_draft_is_a_stop_before_any_session() {
    let fx = Fx::with(&passing(), false);
    let run = fx.run_mission(&[], &[]);
    assert_stop(
        &run,
        "a draft is written and validated by the human first",
        "minifactory mission ready MIS-0001",
    );
    assert!(fx.sessions().is_empty());
    assert!(fx.log().is_empty());
    assert!(!fx.worktree().exists(), "a worktree was made for a draft");
}

#[test]
fn a_mission_ref_damaged_by_the_coder_is_a_stop_that_keeps_the_coder_step() {
    let fx = Fx::new();
    let run = fx.run_mission(&[("AGENT_CODER", "corrupt")], &[]);
    assert_stop(&run, "MIS-0001", "minifactory show MIS-0001");
    // The coder step was said before the failure, and is not lost.
    let _ = line_with(&run, &["coder"]);
    assert_eq!(fx.launched(), ["coder"]);
}

#[test]
fn a_mission_ref_damaged_by_the_coder_gives_a_stop_and_the_coder_step_in_json() {
    let fx = Fx::new();
    let run = fx.run_mission(&[("AGENT_CODER", "corrupt")], &["--json"]);
    assert_eq!(run.code, 1, "{}{}", run.stdout, run.stderr);
    let json = run.json();
    assert_eq!(json["merged"], false, "{json}");
    assert_eq!(json["stop"]["next"], "minifactory show MIS-0001", "{json}");
    assert!(
        json["stop"]["reason"]
            .as_str()
            .unwrap()
            .contains("MIS-0001"),
        "{json}"
    );
    let steps = json["steps"].as_array().unwrap();
    assert!(
        steps
            .iter()
            .any(|step| step.as_str().unwrap().contains("coder")),
        "{json}"
    );
}

#[test]
fn a_plain_file_at_the_worktree_path_is_a_stop_that_names_the_worktree_and_launches_nothing() {
    let fx = Fx::new();
    let path = fx.worktree();
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, "not a worktree").unwrap();
    let run = fx.run_mission(&[], &[]);
    assert_stop(&run, "worktree", "minifactory show MIS-0001");
    assert!(fx.log().is_empty(), "a session was launched");
    assert!(fx.sessions().is_empty());
}

#[test]
fn a_mission_that_does_not_exist_is_refused() {
    let fx = Fx::new();
    let mut command = minifactory(&fx.repo.path);
    command.envs(fx.envs()).args(["run", "MIS-0009"]);
    let output = command.timeout(WAIT).output().unwrap();
    let run = Run {
        code: output.status.code().unwrap_or(-1),
        stdout: String::from_utf8(output.stdout).unwrap(),
        stderr: String::from_utf8(output.stderr).unwrap(),
    };
    let line = run.assert_one_line_error();
    assert!(line.contains("MIS-0009"), "{line}");
    assert!(fx.log().is_empty());
}

#[test]
fn an_agent_role_is_refused() {
    let fx = Fx::new();
    for role in ROLES {
        let mut command = minifactory(&fx.repo.path);
        command
            .envs(fx.envs())
            .env("MINIFACTORY_ROLE", role)
            .args(["run", "MIS-0001"]);
        let output = command.timeout(WAIT).output().unwrap();
        let run = Run {
            code: output.status.code().unwrap_or(-1),
            stdout: String::from_utf8(output.stdout).unwrap(),
            stderr: String::from_utf8(output.stderr).unwrap(),
        };
        let line = run.assert_one_line_refusal();
        assert!(line.contains("run"), "{role}: {line}");
        assert!(line.contains(&format!("agent:{role}")), "{role}: {line}");
        assert!(line.contains("human gate"), "{role}: {line}");
    }
    assert!(fx.log().is_empty(), "an agent session launched the run");
    assert!(fx.sessions().is_empty());
}

#[test]
fn every_session_runs_in_the_worktree_one_at_a_time() {
    let fx = Fx::new();
    fx.verdicts(&["notvalid", "valid"]);
    let run = fx.run_mission(&[], &[]);
    assert_merged(&fx, &run);
    let wt = fx.worktree();
    let log = fx.log();
    // Four sessions, a start and an end each.
    assert_eq!(log.len(), 8, "{log:?}");
    for (what, role, dir, _) in &log {
        assert_eq!(Path::new(dir), wt, "{what} {role} ran in {dir}");
    }
    // Each end comes before the next start, in the order of the log.
    for pair in log.chunks(2) {
        assert_eq!(pair[0].0, "start");
        assert_eq!(pair[1].0, "end");
    }
    let times: Vec<u128> = log.iter().map(|(.., at)| *at).collect();
    assert!(
        times.windows(2).all(|pair| pair[0] <= pair[1]),
        "sessions overlap: {log:?}"
    );
}

#[test]
fn the_timeout_reaches_run() {
    let fx = Fx::new();
    let run = fx.run_mission(&[("AGENT_CODER", "sleep")], &["--timeout", "1"]);
    assert_stop(
        &run,
        "the coder ended without moving the mission",
        "minifactory show MIS-0001",
    );
    line_with(&run, &["phase coder", "timed-out"]);
    assert_eq!(fx.sessions().len(), 1);
    assert_eq!(fx.launched(), ["coder"]);
}

#[test]
fn a_stop_with_json_says_why_in_one_value() {
    let fx = Fx::new();
    let run = fx.run_mission(&[("AGENT_CODER", "none")], &["--json"]);
    assert_eq!(run.code, 1, "{}{}", run.stdout, run.stderr);
    let json = run.json();
    assert_eq!(json["merged"], false);
    assert_eq!(
        json["stop"]["reason"],
        "the coder ended without moving the mission"
    );
    assert_eq!(json["stop"]["next"], "minifactory show MIS-0001");
    assert_eq!(json["steps"].as_array().unwrap().len(), 1, "{json}");
    assert!(json["error"]["why"].is_string(), "{json}");
}

// MIS-0056 milestone 2: the merge step of `orchestrate` says what the push did.

/// A bare authority as `origin`, the repository's authority, whose HEAD names the base.
fn authority_on_base(fx: &Fx) -> PathBuf {
    let bare = fx.repo.outside().join("authority.git");
    std::fs::create_dir_all(&bare).unwrap();
    git(&bare, &["init", "-q", "--bare"]);
    fx.repo
        .git(&["remote", "add", "origin", bare.to_str().unwrap()]);
    let set = fx.repo.run(&["init", "--authority", "origin"]);
    assert_eq!(set.code, 0, "{}", set.stderr);
    let base = fx.repo.git(&["symbolic-ref", "--short", "HEAD"]);
    fx.repo.git(&["push", "-q", "origin", &base]);
    git(
        &bare,
        &["symbolic-ref", "HEAD", &format!("refs/heads/{base}")],
    );
    bare
}

#[test]
fn the_push_lines_follow_the_merge_line_and_the_mission_branch_reaches_the_authority() {
    let fx = Fx::new();
    let bare = authority_on_base(&fx);
    let run = fx.run_mission(&[], &[]);
    assert_merged(&fx, &run);
    let base = fx.repo.git(&["symbolic-ref", "--short", "HEAD"]);
    let lines: Vec<&str> = run.stdout.lines().collect();
    assert_eq!(lines.len(), 5, "{}", run.stdout);
    assert!(lines[2].starts_with("merged MIS-0001 into"), "{}", lines[2]);
    assert_eq!(lines[3], "pushed minifactory/MIS-0001 origin");
    assert_eq!(
        lines[4],
        format!(
            "unpushed {base} origin it is the default branch; git push origin {base} publishes it"
        )
    );
    assert_eq!(
        git(&bare, &["rev-parse", "refs/heads/minifactory/MIS-0001"]),
        fx.repo
            .git(&["rev-parse", "refs/heads/minifactory/MIS-0001"])
    );
}

#[test]
fn a_push_the_authority_refuses_is_a_warning_on_stderr_and_the_mission_is_merged() {
    let fx = Fx::new();
    let bare = authority_on_base(&fx);
    let tree = git(&bare, &["hash-object", "-t", "tree", "-w", "--stdin"]);
    let other = git(&bare, &["commit-tree", &tree, "-m", "another history"]);
    git(
        &bare,
        &["update-ref", "refs/heads/minifactory/MIS-0001", &other],
    );
    let run = fx.run_mission(&[], &[]);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    assert_eq!(fx.mission().state, MissionState::Done);
    assert!(
        run.stdout.contains("merged MIS-0001 into"),
        "{}",
        run.stdout
    );
    let warnings: Vec<&str> = run.stderr.trim_end().lines().collect();
    assert_eq!(warnings.len(), 1, "{:?}", run.stderr);
    assert!(
        warnings[0].contains("minifactory/MIS-0001 not pushed to origin:")
            && warnings[0].ends_with("; git push origin minifactory/MIS-0001"),
        "{}",
        warnings[0]
    );
}

// MIS-0072: a stop is said once in the human form, whatever the length of its reason.

#[test]
fn a_stop_with_a_long_reason_is_said_once_in_the_human_form() {
    let fx = Fx::new();
    let run = fx.run_mission(
        &[("AGENT_CODER", "asklong"), ("MINIFACTORY_FORM", "human")],
        &[],
    );
    assert_eq!(run.code, 1, "{}{}", run.stdout, run.stderr);
    let all = format!("{}{}", run.stdout, run.stderr);
    assert_eq!(all.matches("which-name-20").count(), 1, "{all}");
    assert_eq!(
        all.matches("minifactory answer QST-0001").count(),
        1,
        "{all}"
    );
    assert_eq!(all.matches('✗').count(), 1, "{all}");
    assert_eq!(all.matches('→').count(), 1, "{all}");
}

#[test]
fn a_stop_with_a_long_reason_keeps_its_plain_form() {
    let fx = Fx::new();
    let run = fx.run_mission(
        &[("AGENT_CODER", "asklong"), ("MINIFACTORY_FORM", "plain")],
        &[],
    );
    assert_stop(&run, "which-name-20", "minifactory answer QST-0001");
}

#[test]
fn a_stop_with_a_long_reason_keeps_its_json_form() {
    let fx = Fx::new();
    let run = fx.run_mission(&[("AGENT_CODER", "asklong")], &["--json"]);
    assert_eq!(run.code, 1, "{}{}", run.stdout, run.stderr);
    let json = run.json();
    let reason = json["stop"]["reason"].as_str().unwrap();
    assert!(reason.contains("which-name-20"), "{reason}");
    assert_eq!(json["stop"]["next"], "minifactory answer QST-0001 <TEXT>");
    assert!(run.stderr.contains("which-name-20"), "{}", run.stderr);
}
