+++
id = "MIS-0092"
title = "Steward: `orchestrate` launches a steward session every N done missions, set by `[steward]` in the rules file"
status = "draft"
lane = "full"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0016", "DEC-0021", "DEC-0026", "DEC-0034", "DEC-0040", "DEC-0050", "DEC-0051", "DEC-0053"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0051-a-steward-proposes-initiatives-every-n-missions.md",
  "work/decisions/DEC-0050-rules-on-notes-propose-never-decide.md",
  "work/missions/MIS-0088-rules-run-at-their-points-and-write-drafts-alerts-and-inbox-entries/mission.md",
  "crates/minifactory-model/src/rule/parse.rs",
  "crates/minifactory-cli/src/rules.rs",
  "crates/minifactory-cli/src/orchestrate.rs",
]
touches = [
  "crates/minifactory-model/src/rule.rs",
  "crates/minifactory-model/src/rule/parse.rs",
  "crates/minifactory-model/src/rule/steward.rs",
  "crates/minifactory-model/src/rule/tests.rs",
  "crates/minifactory-cli/src/rules.rs",
  "crates/minifactory-cli/src/orchestrate.rs",
  "crates/minifactory-cli/src/orchestrate/steward.rs",
  "crates/minifactory-cli/src/init.rs",
  "crates/minifactory-cli/tests/cli/main.rs",
  "crates/minifactory-cli/tests/cli/rules.rs",
  "crates/minifactory-cli/tests/cli/init.rs",
  "crates/minifactory-cli/tests/cli/orchestrate_steward.rs",
  "docs/getting-started.md",
]
drives = []
+++

## Objective

DEC-0051 adds a `steward` role that reads the course and proposes draft initiatives. MIS-0091 gives the role, its project-bound sessions and the manual launch `minifactory run --steward`; MIS-0090 gives every session its drive. Nothing launches a steward on its own yet. After this mission, `.minifactory/rules.toml` may hold a `[steward]` table with `every = N`; `minifactory orchestrate` then launches one steward session, as `run --steward` does, at a point between two missions, once N missions have reached `done` since the last steward session that ended (or since the first mission when no steward session has ended), and never while a steward session runs. With no table, nothing launches and every output is as before. `minifactory rules check` gains a `steward` line that says how many missions are done since the last steward and whether `orchestrate` would launch one. `minifactory init`'s example file shows the table, commented out (DEC-0053).

## Scope

**Out of scope.**
- The steward role, its session record, its marker checks and its instructions: MIS-0091.
- `minifactory run --steward` itself, its refusals, its prompt and its agent configuration: MIS-0091. This mission calls it as it is.
- Launching a steward from any command other than `orchestrate` (`run <MIS-ID>`, `merge`, `review valid`, the rules' run after a note or a verdict): DEC-0051 names `orchestrate`.
- Launching a steward when `orchestrate` carries no mission (the `queue empty` case) or before its first mission: the launch point is after a carried mission.
- Showing the steward session on the live screen of `orchestrate`: the screen stays as it is; the steward appears in the summary lines and the JSON only.
- Counting by anything other than `done` missions (merged, abandoned, notes, initiatives), or a per-initiative count: DEC-0051 counts missions done.
- A `[steward]` key other than `every`: refused, see milestone 1.
- Writing the example table active in `init`: DEC-0053 keeps the examples commented out.

**Accepted risks.**
- Times are whole seconds. A mission whose `done` record falls in the same second as the end of the last steward session is not counted. Bounded to the missions done in that one second; the count uses "strictly after", as `missions_since` does (MIS-0087), so a mission is never counted on both sides of a steward session.
- Two `orchestrate` runs on one clone, or runs on two clones before a `sync`, can each decide a steward is due. On one clone, `run --steward` refuses while a steward session runs (MIS-0091), and `orchestrate` reports that refusal as a launch that did not happen; two runs whose stewards do not overlap can still both launch for the same count. Accepted: DEC-0021 has one orchestrator per human, and refs from two clones are not checked together (DEC-0006).
- A steward session left `stale` (no end, silent for three intervals) neither blocks a launch nor counts as ended: `run --steward` records it lost as `run` does for mission sessions, and the count then starts from that lost time.
- A launch that ends in failure (`failed`, `timed_out`, a non-zero exit) is an ended session and resets the count like any other end.

**Review focus.**
- Off by one at the boundary: N-1 done since the last end is no launch, N is a launch; a mission done in the second of the end is not counted; a lost steward session counts as ended at its lost time (milestone 1).
- A running steward session blocks the launch whatever the count, in `rules check` and in `orchestrate` (milestones 1, 2 and 3).
- Never twice for the same count: after a steward session ends, the next launch waits for N more missions; a launch that recorded no session is not tried again in the same run (milestone 3).
- An interrupt during the steward session starts nothing more, as between two missions (DEC-0026) (milestone 3).
- Without a `[steward]` table, `orchestrate` and `rules check` print what they printed before, byte for byte (milestones 2 and 3).

## Milestones

1. **The rules file reads a `[steward]` table, and a pure function says whether a steward is due, tests first.** `RuleSet` gains `steward: Option<Steward>`, with `pub struct Steward { pub every: NonZeroU32 }` in `rule.rs`; `parse` (exists in `rule/parse.rs`) accepts the top-level key `steward` beside `rule`, in any position in the file. A file with only a `[steward]` table has no rules and a steward; a file without one has `steward` none, and every file accepted today parses to the same rules. Refusals, each with a new variant `RuleError::Steward { key: String, cause: String }` displayed `{key} {cause}`: `steward` that is not a table (`steward = 3`, `[[steward]]`) gives key `steward`, cause `is not a table`; a missing `every` gives key `steward.every`, cause `is missing`; an `every` that is not an integer from 1 fitting a `u32` (`0`, `-1`, `1.5`, `"3"`, `4294967296`) gives key `steward.every` and the cause `positive` gives today (exists, reuse). A key in the table other than `every` gives `RuleError::UnknownKey { rule: None, key: "steward.<key>" }`. A new module `rule/steward.rs` holds `pub fn steward_due(steward: &Steward, missions: &[MissionFacts], sessions: &[Session], now: Timestamp) -> StewardDue`, with `pub struct StewardDue { pub done: u32, pub running: Option<SessionId>, pub launch: bool }`. Only sessions whose role is `steward` count. The base is the latest `SessionEnd::at` among them, `Ended` or `Lost`; `done` is the number of missions whose `done_at` is strictly after the base, or of every mission with a `done_at` when no steward session has an end. `running` is the lowest-numbered steward session whose `state(now)` is `running`. `launch` is true when `running` is none and `done >= every`. Unit tests in `rule/tests.rs`, written first, for each refusal and acceptance above, and for `steward_due`: no steward session; one ended at T with missions done at T and at T+1; a lost session as the base; the latest of two ends; a coder session ending later that does not move the base; a running steward with `done >= every`; a stale steward (no end, silent three intervals) that neither blocks nor is a base; `done == every - 1` and `done == every`. Leaves every CLI change to milestones 2 to 4. If `Role` has no `steward` variant or a steward `Session` cannot be built in a unit test, stop and say so in the report: MIS-0091 is not in place.

2. **`minifactory rules check` prints the steward line, tests first.** When the file holds a `[steward]` table, `rules check` (exists in `rules.rs`) reads every session of the store, as `orchestrate`'s `session_ids` and `run.rs` read them (exist, reuse; one that cannot be read is left out), and the missions' done times through `facts` (exists, reuse), calls `steward_due` with `now()`, and prints, after the rule lines (or after `rules none` when the file declares no rule), one line: `steward every <N> done <K> launch yes`, `steward every <N> done <K> launch no`, or `steward every <N> done <K> launch no running <SES-ID>`. The JSON gains `"steward": { "every": N, "done": K, "launch": bool, "running": "<SES-ID>" | null }`. Without the table, the text and the JSON are what they are today, with no `steward` key. A file refused for its `[steward]` table exits 1 with the existing `cannot use the rules in .minifactory/rules.toml` line and the cause of milestone 1. It still writes nothing. End-to-end tests first in `tests/cli/rules.rs`: done missions carried with the helpers of `tests/cli/common.rs` (exist, reuse), steward session records written to the store in the test with chosen times, as `tests/cli/run_questions.rs` reads sessions; `state_of` equal before and after each run. Leaves the launch to milestone 3.

3. **`orchestrate` launches the steward between missions when it is due, tests first.** In `run_queue` (exists in `orchestrate.rs`), after each carried mission whose fate is not `Interrupted`, and before reading the next, `orchestrate` reads `.minifactory/rules.toml` from its own worktree root and, when it holds a `[steward]` table, evaluates `steward_due` as milestone 2 does. When `launch` is true and no signal has been seen, it runs `minifactory run --steward` as a child process the way `start_session` runs `run` (exists, reuse: same binary, `--timeout` passed on when given, the quiet variable under the screen, signals passed on), in the directory it was started in, waits for it, and finds the new steward session as the newest steward session above the ones known before the launch. The decision, given the due result and whether an earlier attempt of this run recorded no session, is a pure function in `orchestrate/steward.rs`: an attempt that recorded no session is not tried again in the same run. Output: after the line of the mission it followed, `steward <SES-ID> after <MIS-ID>` for a launch, `steward not launched after <MIS-ID>: <cause on one line>` when it was due and a steward session runs, the launch recorded no session, or the rules file is refused; the JSON gains `"stewards": [ { "after", "session", "cause" } ]` only when it holds an entry. No `steward` line and no `stewards` key when nothing was due. The steward's outcome never changes the exit code, except an interrupt seen during it, which ends the queue as an interrupt between two missions does: nothing more starts, the rest is `not_reached`. Unit tests first for the pure function, then end-to-end tests in a new `tests/cli/orchestrate_steward.rs` with the fixtures of `tests/cli/orchestrate.rs` and `tests/cli/orchestrate_queue.rs` (exist, reuse) and an agent wrapper written by the test file: it delays the coder by more than one second, so a mission's `done` falls after the previous steward end, and makes the steward exit 0, exit 7, or wait for an interrupt, by an environment variable. If `run --steward` does not exist, takes no `--timeout`, or does not refuse while a steward session runs, stop and say so in the report.

4. **`minifactory init`'s example file shows the `[steward]` table, commented out, and the guide says how the steward is launched, tests first.** `EXAMPLE_RULES` (exists in `init.rs`) gains, before the first rule, a `## ` comment naming DEC-0051 and saying that `orchestrate` launches a steward every `every` done missions, then `# [steward]` and `# every = 20`. Every line stays commented; a file already there is still left byte for byte. `docs/getting-started.md`'s Rules section gains a short paragraph: the table, its one key, when `orchestrate` launches, that a running steward blocks it, the `steward` line of `rules check`, and `run --steward` for a launch by hand. Tests first in `tests/cli/init.rs`: the written file contains `# [steward]` and `# every = 20`; the existing test that strips the `# ` prefixes and runs `rules check` now expects the three `rule <name> none` lines then `steward every 20 done 0 launch no`, the one assertion this mission changes in an existing test.

## Checklist

- [ ] `parse` accepts `[steward]` with `every = 1` and `every = 4294967295`, before or after the `[[rule]]` tables and alone in a file, and gives `steward` none for a file without it; it refuses `steward = 3`, `[[steward]]`, a table without `every`, `every` of `0`, `-1`, `1.5`, `"3"` and `4294967296`, each with key `steward` or `steward.every` and its cause, and a key `steward.colour` as an unknown key. Every existing test of `rule/tests.rs` passes unchanged. Shown by unit tests in `rule/tests.rs`.
- [ ] `steward_due` counts the missions done strictly after the latest end (ended or lost) of a steward session, or every done mission when none has ended; a mission done in the second of that end is not counted and one done the second after is; a coder session's end does not move the base; `launch` is false at `every - 1` and true at `every`. Shown by unit tests in `rule/tests.rs`.
- [ ] A steward session in state `running` makes `launch` false and `running` its id, whatever `done` is; a `stale` one does not, and is not a base. Shown by unit tests in `rule/tests.rs`.
- [ ] `rules check` with `[steward] every = 2` prints `steward every 2 done 0 launch no` with no done mission, `steward every 2 done 2 launch yes` after two missions done and no steward session, `steward every 2 done 0 launch no` after a steward session that ended after them, and `steward every 2 done 2 launch no running <SES-ID>` with a running steward session; `--json` holds the same values under `steward`. Every ref is equal before and after each run (`state_of`). Shown by end-to-end tests in `tests/cli/rules.rs`.
- [ ] `rules check` with `[steward] every = 0` exits 1 with one line naming `.minifactory/rules.toml` and `steward.every`; without a table its text and JSON have no `steward` line or key, and every existing test of `tests/cli/rules.rs` passes unchanged. Shown by end-to-end tests.
- [ ] `orchestrate` with `[steward] every = 2` and three ready missions launches exactly one steward session, after the second mission merged and before the third mission's coder starts (agent log order), prints `steward <SES-ID> after MIS-0002` after that mission's line, holds one entry in `stewards`, and the store holds exactly one steward session at the end. Shown by an end-to-end test in `tests/cli/orchestrate_steward.rs`.
- [ ] Never twice for the same count: with `every = 1` and two ready missions, one steward session follows each mission, and with `every = 2` and three missions none follows the third. A steward session that ends with exit 7 still resets the count, and the queue goes on to the next mission with the exit code it has without a steward. Shown by end-to-end tests and the unit test of `orchestrate/steward.rs` for the attempt that recorded no session.
- [ ] Never while a steward session runs: with `every = 1` and a steward session record in state `running` in the store, `orchestrate` merges the mission, launches nothing, prints `steward not launched after MIS-0001: <cause naming the running SES-ID>` and exits 0. Shown by an end-to-end test.
- [ ] An interrupt sent while the steward session waits for it ends the run as an interrupt between missions: the steward session ends `interrupted`, no further mission starts, the missions left are `not_reached`, and the exit is the one an interrupt gives today. The test waits with a deadline (DEC-0053, NB-0146). Shown by an end-to-end test.
- [ ] Without a `[steward]` table (no rules file, and a file with rules only), `orchestrate` over two missions launches no steward session, and its text has no `steward` line and its JSON no `stewards` key; with a refused rules file it launches none and prints `steward not launched after <MIS-ID>: ...` and the queue merges; `queue empty` is unchanged with the table. Every existing test of `tests/cli/orchestrate.rs` and `tests/cli/orchestrate_queue.rs` passes unchanged. Shown by end-to-end tests.
- [ ] `init` writes `# [steward]` and `# every = 20` with every line commented; the uncommented file passes `rules check`, which prints the three rule lines then `steward every 20 done 0 launch no`. Shown by tests in `tests/cli/init.rs`.
- [ ] `docs/getting-started.md` describes the `[steward]` table, the launch by `orchestrate`, the `steward` line of `rules check` and `run --steward`. Shown by `git diff docs/getting-started.md`.
- [ ] Preserved behaviour: every existing test passes with its assertions unchanged, apart from the one test of `tests/cli/init.rs` named in milestone 4. `git diff --stat` against the starting commit lists only files in `touches` and this mission's folder.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.** DEC-0051 is the rule: the table, its key, `orchestrate` as the one launcher, the human's `run --steward`. DEC-0050 and MIS-0088 give the rules file, how the CLI reads it from the worktree root, and how `rules check` and `init` were built; follow them. `rule/parse.rs` is where the top-level keys are refused today. `rules.rs` holds `read_set`, `facts` and `done_time`, which this mission reuses. `orchestrate.rs` holds `run_queue`, `carry`, `start_session`, `session_ids` and the interrupt handling. Read MIS-0090's and MIS-0091's `mission.md` and `report.md` (`work/missions/MIS-0090-*/`, `work/missions/MIS-0091-*/`) before milestone 1: they are not listed above because they were written at the same time as this mission.

**Choices made by the author.**
- The due rule is pure and lives in the model (`rule/steward.rs`), beside the rules it is declared with, so `rules check` and `orchestrate` give one answer from one function.
- "Ended" is any recorded end, `Ended` or `Lost`. A `stale` session has no end and is not running: it neither counts nor blocks, and `run --steward` records it lost (see Accepted risks).
- The launch point is after each carried mission, the last one included, and never before the first or with an empty queue: "between missions" without starting a steward that no mission of this run made due.
- A launch that recorded no session is not tried again in the same run: a broken steward configuration would otherwise be retried after every mission. The next `orchestrate` tries again.
- The rules file is read again at each launch point, so a table added during a run counts from the next point.
- The steward never changes `orchestrate`'s exit code except by an interrupt: the exit says whether the missions merged, which is what `orchestrate` is for.
- `every = 20` in the example follows the human's own figure of about twenty missions (2026-12-01); it is commented out, and each repository sets its own.

**Existing code to reuse.** `rule::parse` and its `positive`; `MissionFacts`; `Session::state`, `SessionEnd::at`; `rules.rs`'s `read_set`, `facts`, `done_time`, `FILE`; `orchestrate.rs`'s `start_session`, `session_ids`, `latest_session`, `interrupt_stop`, `Watch`; `write::now`; `init.rs`'s `EXAMPLE_RULES` and `write_rules`; the `Fx`, `add_mission`, `queue` and agent log helpers of `tests/cli/orchestrate.rs` and `tests/cli/orchestrate_queue.rs`; `state_of` and the review helpers of `tests/cli/common.rs`; `next_second` where a test needs two writes in different seconds.

**Stop conditions.** If MIS-0090 or MIS-0091 is not merged, or does not give a `steward` role, a steward session record readable with the existing session listing, and a `run --steward` that records one session, takes `--timeout` and refuses while a steward session runs, stop and say what is missing. If a change is needed outside `touches` (`run.rs`, `session.rs`, `cli.rs`, the fake agent in `tests/cli/orchestrate.rs`), stop and say so in the report. If a decision listed above looks wrong, stop and say so; do not edit it.

**Notebook.** No open note of `work/notebook/` is about the steward or its launch; this mission closes none. NB-0146 (DEC-0053: signal tests that wait get a deadline) applies to the interrupt test of milestone 3.
