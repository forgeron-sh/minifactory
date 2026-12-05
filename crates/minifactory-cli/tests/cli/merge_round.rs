//! MIS-0064 milestone 2: a conflict at the merge of a done mission opens a merge round that
//! the coder works and the reviewer judges, then the merge is tried again (DEC-0042).
//! Through the binary, real git repositories and the fake agent of `orchestrate`.

use minifactory_model::{FixId, FixSnapshot, MissionState};

use crate::common::*;
use crate::orchestrate::{Fx, check, passing};

const PATHS: [&str; 2] = ["shared.txt", "work.txt"];
const HELD_NEXT: &str = "resolve on minifactory/MIS-0001, then minifactory mission release MIS-0001 and minifactory run MIS-0001";

fn base(fx: &Fx) -> String {
    fx.repo.git(&["symbolic-ref", "--short", "HEAD"])
}

fn state_file(fx: &Fx, name: &str, text: &str) {
    std::fs::write(fx.state.join(name), text).unwrap();
}

/// MIS-0001 is done and not merged, on the base as it was. MIS-0002 is then carried to its
/// merge, and both missions changed `work.txt`; `shared.txt` is changed on both sides too.
/// The next merge of MIS-0001 conflicts.
fn conflicting(checks: &str) -> Fx {
    conflicting_in(Fx::with(checks, true))
}

fn conflicting_in(fx: Fx) -> Fx {
    fx.add_mission(true);
    state_file(&fx, "base", &base(&fx));
    state_file(&fx, "merge_fixes", "FIX-0001\nFIX-0002\nFIX-0003\n");
    // The coder, then the reviewer, of MIS-0001; it is done.
    for _ in 0..2 {
        let step = fx.run_mission(&[], &["--step"]);
        assert_eq!(step.code, 0, "{}{}", step.stdout, step.stderr);
    }
    assert_eq!(fx.mission().state, MissionState::Done);
    write_file(&fx.worktree(), "shared.txt", "from the mission\n");
    git(&fx.worktree(), &["add", "shared.txt"]);
    git(
        &fx.worktree(),
        &["commit", "-q", "-m", "shared on the mission"],
    );
    let second = fx.run_mission_ids(&["MIS-0002"]);
    assert_eq!(second.code, 0, "{}{}", second.stdout, second.stderr);
    write_file(&fx.repo.path, "shared.txt", "from the base\n");
    fx.repo.git(&["add", "shared.txt"]);
    fx.repo.git(&["commit", "-q", "-m", "shared on the base"]);
    fx
}

fn fix_of(fx: &Fx, number: u32) -> FixSnapshot {
    fx.repo
        .store()
        .read::<FixSnapshot>(FixId::new(number))
        .unwrap()
        .unwrap()
        .snapshot
}

fn tip(fx: &Fx) -> String {
    fx.base_tip()
}

#[test]
fn the_second_mission_of_two_that_changed_the_same_files_merges_after_a_merge_round() {
    let fx = conflicting(&passing());
    let before = tip(&fx);
    let run = fx.run_mission(&[], &[]);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    assert_eq!(run.stderr, "");
    // A coder and a reviewer for the merge round, then the merge landed.
    assert_eq!(
        fx.launched(),
        [
            "coder", "reviewer", "coder", "reviewer", "coder", "reviewer"
        ]
    );
    let mission = fx.mission();
    assert_eq!(mission.state, MissionState::Done);
    assert_eq!(mission.merge_rounds, 1);
    assert_eq!(mission.round, 0);
    assert_eq!(mission.merge_fix, None);
    assert_ne!(tip(&fx), before, "the base did not advance");
    assert_eq!(
        fx.repo.git(&["log", "-1", "--format=%s"]),
        format!("Merge MIS-0001 into {}", base(&fx))
    );
    // What the coder resolved is in the base.
    for path in PATHS {
        assert_eq!(
            std::fs::read_to_string(fx.repo.path.join(path)).unwrap(),
            "merged by the coder\n",
            "{path}"
        );
    }
    // The merge round's item: titled, naming the base commit and each path, done.
    let item = fix_of(&fx, 1);
    assert_eq!(item.item.merge_round, 1);
    assert_eq!(item.item.round, 0);
    assert_eq!(
        item.item.title,
        format!("Merge {} into minifactory/MIS-0001", base(&fx))
    );
    assert!(item.item.body.contains(&before), "{}", item.item.body);
    for path in PATHS {
        assert!(item.item.body.contains(path), "{}", item.item.body);
    }
    assert!(item.state.is_done());
    // The branch the reviewer judged holds a merge commit of the base as it was.
    let merges = fx
        .repo
        .git(&["log", "--merges", "--format=%H", "minifactory/MIS-0001"]);
    let merge = merges.lines().next().expect("a merge commit on the branch");
    assert_eq!(fx.repo.git(&["rev-parse", &format!("{merge}^2")]), before);
    // The run said so.
    assert!(
        run.stdout
            .lines()
            .any(|line| line.starts_with("conflict MIS-0001 merge round 1 ")),
        "{}",
        run.stdout
    );
    assert!(
        run.stdout
            .lines()
            .any(|line| line.starts_with("merged MIS-0001 into")),
        "{}",
        run.stdout
    );
}

#[test]
fn the_base_does_not_move_on_a_merge_round_the_reviewer_refused() {
    let fx = conflicting(&passing());
    let before = tip(&fx);
    // The merge step conflicts and opens the round; the coder works it; the reviewer
    // refuses it.
    fx.verdicts(&["notvalid"]);
    state_file(&fx, "fixes", "1");
    let opened = fx.run_mission(&[], &["--step"]);
    assert_eq!(opened.code, 0, "{}{}", opened.stdout, opened.stderr);
    assert!(
        opened
            .stdout
            .contains("next minifactory run MIS-0001 --step"),
        "{}",
        opened.stdout
    );
    assert_eq!(fx.mission().state, MissionState::Running);
    assert_eq!(fx.mission().merge_rounds, 1);
    for _ in 0..2 {
        let step = fx.run_mission(&[], &["--step"]);
        assert_eq!(step.code, 0, "{}{}", step.stdout, step.stderr);
    }
    // Not valid: an ordinary fix round, and the base is where it was.
    let mission = fx.mission();
    assert_eq!(mission.state, MissionState::Running);
    assert_eq!(mission.round, 1);
    assert_eq!(mission.merge_rounds, 1);
    assert_eq!(tip(&fx), before);
    // The fixer works it, the reviewer finds it valid, and the merge lands.
    let rest = fx.run_mission(&[], &[]);
    assert_eq!(rest.code, 0, "{}{}", rest.stdout, rest.stderr);
    assert_eq!(fx.mission().state, MissionState::Done);
    assert_ne!(tip(&fx), before);
    assert!(fx.launched().contains(&"fixer".to_owned()));
}

#[test]
fn the_third_conflict_stops_the_run_with_its_paths_and_the_next_command() {
    let fx = conflicting(&passing());
    state_file(&fx, "move_base", "");
    let run = fx.run_mission(&[], &[]);
    assert_eq!(run.code, 1, "{}{}", run.stdout, run.stderr);
    // Two merge rounds, each with its coder and reviewer, then the stop.
    assert_eq!(
        fx.launched(),
        [
            "coder", "reviewer", "coder", "reviewer", "coder", "reviewer", "coder", "reviewer"
        ]
    );
    // `run` holds the mission as done, as the queue does (NB-0208).
    let mission = fx.mission();
    assert_eq!(mission.state, MissionState::Held);
    assert_eq!(mission.merge_rounds, 2);
    let hold = mission.held.expect("a hold");
    assert_eq!(hold.from, MissionState::Done);
    assert!(hold.reason.contains("work.txt"), "{}", hold.reason);
    assert_eq!(hold.next, HELD_NEXT);
    // The inbox shows it, with the release to run.
    let status = run_form(&fx.repo.path, "plain", &["status"]);
    assert!(
        !status.stdout.starts_with("waits none"),
        "{}",
        status.stdout
    );
    assert!(status.stdout.contains("MIS-0001"), "{}", status.stdout);
    let stop = run
        .stdout
        .lines()
        .find(|line| line.starts_with("stopped "))
        .unwrap_or_else(|| panic!("no stop in {}{}", run.stdout, run.stderr));
    assert!(stop.contains("work.txt"), "{stop}");
    assert!(
        run.stdout
            .lines()
            .any(|line| line == format!("next {HELD_NEXT}")),
        "{}",
        run.stdout
    );
    assert!(!run.stdout.contains("minifactory merge"), "{}", run.stdout);
    assert!(!run.stderr.contains("minifactory merge"), "{}", run.stderr);
}

#[test]
fn orchestrate_holds_a_mission_at_its_third_conflict_as_done() {
    let fx = conflicting(&passing());
    state_file(&fx, "move_base", "");
    let before = tip(&fx);
    let run = fx.queue(&[], &[]);
    assert_eq!(run.code, 1, "{}{}", run.stdout, run.stderr);
    let mission = fx.mission();
    assert_eq!(mission.state, MissionState::Held);
    assert_eq!(mission.merge_rounds, 2);
    let hold = mission.held.expect("a hold");
    assert_eq!(hold.from, MissionState::Done);
    assert!(hold.reason.contains("work.txt"), "{}", hold.reason);
    assert_eq!(hold.next, HELD_NEXT);
    // The base moved only by the change the fake coder made to it while each of the two
    // rounds was worked: no merge of MIS-0001 landed.
    assert_ne!(tip(&fx), before);
    assert_eq!(
        fx.repo
            .git(&["log", "--format=%s", &format!("{before}..HEAD")]),
        "moved\nmoved"
    );
    // After the human resolved it, release and run carry on.
    step(&fx.repo.path, &["mission", "release", "MIS-0001"]);
    assert_eq!(fx.mission().state, MissionState::Done);
}

#[test]
fn a_check_that_fails_on_the_merged_result_still_holds_and_the_base_stays() {
    let fx = conflicting(&check("flag", "test ! -f broken.flag"));
    state_file(&fx, "break", "");
    let before = tip(&fx);
    let run = fx.run_mission(&[], &[]);
    assert_eq!(run.code, 1, "{}{}", run.stdout, run.stderr);
    let stop = run
        .stdout
        .lines()
        .find(|line| line.starts_with("stopped "))
        .unwrap_or_else(|| panic!("no stop in {}{}", run.stdout, run.stderr));
    assert!(stop.contains("flag"), "{stop}");
    assert!(
        run.stdout.lines().any(|line| line
            .starts_with("next fix it on minifactory/MIS-0001, then run minifactory run MIS-0001")),
        "{}",
        run.stdout
    );
    assert_eq!(tip(&fx), before, "the base moved");
    let mission = fx.mission();
    assert_eq!(mission.state, MissionState::Held);
    assert_eq!(mission.held.expect("a hold").from, MissionState::Done);
    assert_eq!(mission.merge_rounds, 1);
    // The human sees it: release is accepted, and the mission is done again.
    step(&fx.repo.path, &["mission", "release", "MIS-0001"]);
    assert_eq!(fx.mission().state, MissionState::Done);
}

#[test]
fn the_item_of_a_merge_round_is_the_coders_to_start_and_finish_and_not_the_fixers() {
    let fx = conflicting(&passing());
    let opened = fx.run_mission(&[], &["--step"]);
    assert_eq!(opened.code, 0, "{}{}", opened.stdout, opened.stderr);
    let refused = |role: &str, verb: &str| {
        let run = run_as(&fx.repo.path, role, &["fix", verb, "FIX-0001"]);
        run.assert_one_line_refusal().to_owned()
    };
    for verb in ["start", "done"] {
        let line = refused("fixer", verb);
        assert!(line.contains("agent:fixer"), "{line}");
        assert!(line.contains("coder"), "{line}");
        let line = refused("reviewer", verb);
        assert!(line.contains("agent:reviewer"), "{line}");
    }
    let started = run_as(&fx.repo.path, "coder", &["fix", "start", "FIX-0001"]);
    assert_eq!(started.code, 0, "{}{}", started.stdout, started.stderr);
}

#[test]
fn a_step_that_reaches_the_third_conflict_names_run_and_never_merge() {
    let fx = conflicting(&passing());
    state_file(&fx, "move_base", "");
    // Three merge steps, each after the coder and the reviewer of the round before it.
    for round in 1..=2 {
        let merge = fx.run_mission(&[], &["--step"]);
        assert_eq!(merge.code, 0, "{}{}", merge.stdout, merge.stderr);
        assert!(
            merge
                .stdout
                .contains("next minifactory run MIS-0001 --step"),
            "{}",
            merge.stdout
        );
        assert_eq!(fx.mission().merge_rounds, round);
        for _ in 0..2 {
            let step = fx.run_mission(&[], &["--step"]);
            assert_eq!(step.code, 0, "{}{}", step.stdout, step.stderr);
        }
        assert_eq!(fx.mission().state, MissionState::Done);
    }
    let third = fx.run_mission(&[], &["--step"]);
    assert_eq!(third.code, 1, "{}{}", third.stdout, third.stderr);
    assert!(
        third
            .stdout
            .lines()
            .any(|line| line == format!("next {HELD_NEXT}")),
        "{}",
        third.stdout
    );
    let error = third.stderr.trim_end().lines().last().unwrap_or_default();
    assert!(error.contains(HELD_NEXT), "{error}");
    assert!(error.contains("work.txt"), "{error}");
    for text in [&third.stdout, &third.stderr] {
        assert!(!text.contains("minifactory merge"), "{text}");
    }
    assert_eq!(fx.mission().merge_rounds, 2);
    assert_eq!(fx.mission().state, MissionState::Held);
}

#[test]
fn the_merge_command_still_refuses_a_conflict_and_sends_to_run() {
    let fx = conflicting(&passing());
    let before = tip(&fx);
    let merge = run(&fx.repo.path, &["merge", "MIS-0001"]);
    assert_eq!(merge.code, 1, "{}{}", merge.stdout, merge.stderr);
    assert!(merge.stderr.contains("work.txt"), "{}", merge.stderr);
    assert!(
        merge.stderr.contains("then run minifactory run MIS-0001"),
        "{}",
        merge.stderr
    );
    assert!(
        !merge.stderr.contains("minifactory merge"),
        "{}",
        merge.stderr
    );
    assert_eq!(tip(&fx), before);
    // It opened no round: the mission is as it was.
    assert_eq!(fx.mission().state, MissionState::Done);
    assert_eq!(fx.mission().merge_rounds, 0);
}

/// MIS-0001 after the merge step opened its first merge round, and the coder's session.
fn in_a_merge_round() -> Fx {
    let fx = conflicting(&passing());
    let opened = fx.run_mission(&[], &["--step"]);
    assert_eq!(opened.code, 0, "{}{}", opened.stdout, opened.stderr);
    fx
}

#[test]
fn show_gives_the_merge_round_in_the_plain_form() {
    let fx = in_a_merge_round();
    let run = run_form(&fx.repo.path, "plain", &["show", "MIS-0001"]);
    let lines: Vec<&str> = run.stdout.lines().collect();
    assert!(lines.contains(&"round 0"), "{}", run.stdout);
    assert!(lines.contains(&"merge_round 1"), "{}", run.stdout);
    let item = lines
        .iter()
        .find(|line| line.starts_with("fix FIX-0001 "))
        .unwrap_or_else(|| panic!("no item in {}", run.stdout));
    assert!(item.contains(" merge-round-1 "), "{item}");
    assert!(item.contains("Merge "), "{item}");
    // The keyword line is only there once a merge round was opened.
    let clean = Fx::new();
    let run = run_form(&clean.repo.path, "plain", &["show", "MIS-0001"]);
    assert!(!run.stdout.contains("merge_round"), "{}", run.stdout);
}

#[test]
fn show_gives_the_merge_round_in_the_human_form() {
    let fx = in_a_merge_round();
    let run = run_form(&fx.repo.path, "human", &["show", "MIS-0001"]);
    assert!(
        run.stdout.contains("round 0 · merge round 1 · drive"),
        "{}",
        run.stdout
    );
    assert!(
        run.stdout.to_lowercase().contains("merge round 1"),
        "{}",
        run.stdout
    );
    assert!(run.stdout.contains("FIX-0001"), "{}", run.stdout);
    let clean = Fx::new();
    let run = run_form(&clean.repo.path, "human", &["show", "MIS-0001"]);
    assert!(!run.stdout.contains("merge round"), "{}", run.stdout);
}

#[test]
fn show_gives_the_merge_round_in_json() {
    let fx = in_a_merge_round();
    let run = run(&fx.repo.path, &["show", "MIS-0001", "--json"]);
    let value: serde_json::Value = serde_json::from_str(&run.stdout).unwrap();
    assert_eq!(value["mission"]["merge_rounds"], 1, "{value}");
    assert_eq!(value["mission"]["round"], 0, "{value}");
    assert_eq!(value["merge_rounds"][0]["merge_round"], 1, "{value}");
    assert_eq!(
        value["merge_rounds"][0]["fixes"][0]["id"], "FIX-0001",
        "{value}"
    );
    // The round of fix list holds none of it.
    assert_eq!(value["rounds"], serde_json::json!([]), "{value}");
}

/// Configures `resume`, and a wrapper that records each launch's arguments by role before
/// it runs the fake agent. Returns the file the launches are recorded in.
fn recording(fx: &Fx) -> std::path::PathBuf {
    let outside = fx.repo.outside();
    let agent = outside.join("agent.sh");
    let wrapper = outside.join("wrapper.sh");
    let record = outside.join("arguments");
    std::fs::write(
        &wrapper,
        format!(
            "#!/bin/sh\nprintf '%s %s\\n' \"$MINIFACTORY_ROLE\" \"$*\" >> {:?}\nexec /bin/sh {:?} \"$@\"\n",
            record.to_str().unwrap(),
            agent.to_str().unwrap()
        ),
    )
    .unwrap();
    let wrapper = wrapper.to_str().unwrap().to_owned();
    write_file(
        &fx.xdg,
        "minifactory/agent.toml",
        &format!(
            "command = [\"/bin/sh\", {wrapper:?}, \"--session-id\", \"{{agent_session}}\"]\nresume = [\"/bin/sh\", {wrapper:?}, \"--resume\", \"{{agent_session}}\"]\nprompt = \"You are the {{role}} of {{mission}}.\"\n"
        ),
    );
    record
}

#[test]
fn the_coder_of_a_merge_round_resumes_the_latest_coder_session() {
    let fx = Fx::with(&passing(), true);
    let record = recording(&fx);
    let fx = conflicting_in(fx);
    let lines = |record: &std::path::Path| -> Vec<String> {
        std::fs::read_to_string(record)
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect()
    };
    let before = lines(&record);
    let coder = before
        .iter()
        .find(|line| line.starts_with("coder --session-id "))
        .expect("the coder of MIS-0001 started fresh");
    let id = coder.split(' ').nth(2).unwrap().to_owned();
    // The merge step conflicts and opens the round; the next step launches its coder.
    for _ in 0..2 {
        let run = fx.run_mission(&[], &["--step"]);
        assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    }
    assert_eq!(fx.mission().merge_rounds, 1);
    let after = lines(&record);
    let launched = &after[before.len()..];
    let merge = launched
        .iter()
        .find(|line| line.starts_with("coder "))
        .unwrap_or_else(|| panic!("no coder launched for the merge round: {launched:?}"));
    assert!(
        merge.starts_with(&format!("coder --resume {id} ")),
        "{merge} (the coder's id was {id})"
    );
}

// MIS-0071: a merge round whose two sides cannot both stand asks the human (NB-0224), and
// its coder can save its notes in the drive (NB-0223).

/// The coder of a merge round, as a real one that finds the two sides cannot both stand:
/// it starts the item, saves its notes under `fixes/merge-1/` of the mission drive, asks,
/// and ends. Resumed with answers, it resolves as answered and closes the item. Every other
/// role, and the coder of the mission's own milestones, run the shared fake agent.
const ASKING_COACH: &str = r#"#!/bin/sh
export GIT_AUTHOR_NAME=agent GIT_AUTHOR_EMAIL=agent@localhost
export GIT_COMMITTER_NAME=agent GIT_COMMITTER_EMAIL=agent@localhost
mission=$(basename "$(pwd -P)")
if [ "$MINIFACTORY_ROLE" != coder ] || [ ! -e "$AGENT_STATE/coded_$mission" ]; then
    exec /bin/sh "$AGENT_ORIGINAL" "$@"
fi
mf() { "$AGENT_BIN" "$@" >/dev/null; }
stamp() { printf '%s %s %s %s\n' "$1" coder "$(pwd -P)" "$(date +%s%N)" >> "$AGENT_LOG"; }
drive=DRV-0001
stamp start
if [ -z "$MINIFACTORY_ANSWERS" ]; then
    mf fix start FIX-0001 || exit 100
    mkdir -p ".minifactory/drives/$drive/fixes/merge-1"
    printf 'greet: Hi (first mission) or Welcome (second)\n' > ".minifactory/drives/$drive/fixes/merge-1/notes.md"
    mf drive save "$drive" || exit 105
    mf question ask "Which greeting stays?" --option "Hi" --option "Welcome" || exit 70
else
    git merge --no-edit "$(cat "$AGENT_STATE/base")" >/dev/null 2>&1
    for f in $(git diff --name-only --diff-filter=U); do
        printf 'merged by the coder\n' > "$f"
        git add "$f"
    done
    if [ -f "$(git rev-parse --git-path MERGE_HEAD)" ]; then git commit -q --no-edit || exit 101; fi
    mf fix done FIX-0001 || exit 102
fi
stamp end
"#;

/// Makes the merge round's coder the one that asks. Returns nothing: the state is in `fx`.
fn asking(fx: &Fx) {
    let outside = fx.repo.outside();
    let wrapper = outside.join("asking.sh");
    std::fs::write(&wrapper, ASKING_COACH).unwrap();
    write_file(
        &fx.xdg,
        "minifactory/agent.toml",
        &format!(
            "command = [\"/usr/bin/env\", \"AGENT_ORIGINAL={}\", \"/bin/sh\", {:?}]\nprompt = \"You are the {{role}} of {{mission}}.\"\n",
            outside.join("agent.sh").to_str().unwrap(),
            wrapper.to_str().unwrap()
        ),
    );
}

#[test]
fn a_merge_round_coder_saves_its_notes_under_fixes_merge_and_the_drive_keeps_them() {
    let fx = conflicting(&passing());
    asking(&fx);
    let waiting = fx.run_mission(&[], &[]);
    // The coder saved with `drive save` before it asked: exit 105 would have stopped it.
    assert!(
        waiting.stdout.contains("QST-0001"),
        "{}{}",
        waiting.stdout,
        waiting.stderr
    );
    // The save recorded the one file, and a restore brings it back.
    let shown = run(&fx.repo.path, &["show", "DRV-0001", "--json"]);
    assert_eq!(shown.json()["files"], 1, "{}", shown.stdout);
    let folder = fx.worktree().join(".minifactory/drives/DRV-0001");
    std::fs::remove_dir_all(&folder).unwrap();
    let restored = run(&fx.worktree(), &["drive", "restore", "DRV-0001"]);
    assert_eq!(restored.code, 0, "{}{}", restored.stdout, restored.stderr);
    assert_eq!(
        std::fs::read_to_string(folder.join("fixes/merge-1/notes.md")).unwrap(),
        "greet: Hi (first mission) or Welcome (second)\n"
    );
}

#[test]
fn a_merge_round_that_must_choose_waits_on_the_human_then_resumes_and_merges() {
    let fx = conflicting(&passing());
    asking(&fx);
    let before = tip(&fx);
    let waiting = fx.run_mission(&[], &[]);
    assert_eq!(waiting.code, 1, "{}{}", waiting.stdout, waiting.stderr);
    assert!(waiting.stdout.contains("QST-0001"), "{}", waiting.stdout);
    assert_eq!(fx.mission().state, MissionState::Running);
    assert_eq!(fx.mission().merge_rounds, 1);
    assert_eq!(tip(&fx), before, "the base moved before the human answered");
    // Nothing runs while the question waits. The author cannot answer it from the record, so
    // it reaches the human, and status says it waits on them (DEC-0066).
    let declined = run_as(
        &fx.repo.path,
        "author",
        &["question", "decline", "QST-0001", "no record covers it"],
    );
    assert_eq!(declined.code, 0, "{}", declined.stderr);
    let status = run_form(&fx.repo.path, "human", &["status"]);
    assert_eq!(status.code, 0, "{}{}", status.stdout, status.stderr);
    assert!(
        status.stdout.to_lowercase().contains("needs you"),
        "{}",
        status.stdout
    );
    assert!(status.stdout.contains("QST-0001"), "{}", status.stdout);
    let launched = fx.launched();
    // Answered, the same run command resumes the round, the reviewer judges it, it merges.
    let answered = run(&fx.repo.path, &["answer", "QST-0001", "Welcome"]);
    assert_eq!(answered.code, 0, "{}{}", answered.stdout, answered.stderr);
    let run = fx.run_mission(&[], &[]);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    let launched = fx.launched()[launched.len()..].to_vec();
    assert_eq!(launched, ["coder", "reviewer"]);
    assert_eq!(fx.mission().state, MissionState::Done);
    assert_ne!(tip(&fx), before, "the base did not advance");
    assert_eq!(
        fx.repo.git(&["log", "-1", "--format=%s"]),
        format!("Merge MIS-0001 into {}", base(&fx))
    );
    for path in PATHS {
        assert_eq!(
            std::fs::read_to_string(fx.repo.path.join(path)).unwrap(),
            "merged by the coder\n",
            "{path}"
        );
    }
    assert!(fix_of(&fx, 1).state.is_done());
}
