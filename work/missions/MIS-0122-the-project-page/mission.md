+++
id = "MIS-0122"
title = "View: the Project page on `0` (configuration, authority and unsent writes, agent roles, rules and the steward) and the warning line under the project selector"
status = "ready"
lane = "full"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0068", "DEC-0060", "DEC-0052", "DEC-0050", "DEC-0051", "DEC-0029", "DEC-0033", "DEC-0014"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0068-the-view-follows-the-model-and-minifactory-opens-it.md",
  "work/spikes/2026-12-03/view-model-delta.md",
  "crates/minifactory-store/src/transport.rs",
  "crates/minifactory-cli/src/rules.rs",
  "crates/minifactory-cli/src/run.rs",
]
touches = [
  "crates/minifactory-cli/src/overview.rs",
  "crates/minifactory-cli/src/overview/screen.rs",
  "crates/minifactory-cli/src/overview/screen_tests.rs",
  "crates/minifactory-store/src/transport.rs",
  "crates/minifactory-store/src/config.rs",
  "crates/minifactory-store/tests/store/sync.rs",
  "crates/minifactory-cli/src/run.rs",
  "crates/minifactory-cli/src/run/tests.rs",
  "crates/minifactory-cli/src/rules.rs",
  "crates/minifactory-cli/src/view.rs",
  "crates/minifactory-cli/src/view/**",
  "docs/getting-started.md",
]
drives = []
+++

## Objective

The view never says how the project is set up: a repository without `init`, without an authority, with writes the authority has not seen, or where `run` could not launch a role looks like any other (audit gaps 9 and 14, `work/spikes/2026-12-03/view-model-delta.md`). After this mission, key `0` shows DEC-0068's **Project** page, read-only, at the end of the Ledger section: Configuration, Authority, Agent and Rules, each item with the command that changes it; and while the project has no authority, has unsent writes or has a role `run` could not launch, one line under the project selector says so on every page and names the Project page. Every fact comes from the code the commands use (`init`, `sync`, `run --dry-run`, `rules check`), so the page and the commands cannot disagree. It starts from MIS-0117, which moved Settings to `,` and left `0` free.

## Scope

**Out of scope.**
- Any act on the page: it changes nothing, runs nothing, and binds no act key (DEC-0028 has no gate here; `init`, `sync`, `run` and `orchestrate` stay outside the view).
- `minifactory sync`'s, `init`'s, `rules check`'s and `run --dry-run`'s own output: byte for byte unchanged; this mission only shares their reading.
- Network reads: the page never fetches, pushes or lists the authority; "unsent" is what this clone knows from its last fetch or push.
- `minifactory` alone and the refusal of an unconfigured repository: MIS-0116. A project opened from the selector or from `view --all` without a project drive opens as before, and its Project page shows the drive missing.
- The sidebar's other entries, Notes, Settings on `,`, the counts: MIS-0117. The next command on records: MIS-0118.
- A command to show the same facts outside the view (a `minifactory project`): no decision asks for one.

**Accepted risks.**
- A fetch that ends while a push records what it sent may leave a tracking ref one write behind, so a sent ref reads as unsent until the next fetch or push: bounded to that ref, display only, and the store's sync logic reads the tracking refs a fetch writes, never these.
- At a 22-column sidebar the warning line is cut before ` · Project`; the Project entry's count, in the accent tone, names the page there: DEC-0068 asks for one line, and the sidebar is that wide under 140 columns.
- The page is read again at every reading of the store (every two seconds), which reads `rules.toml`, `checks.toml`, `agent.toml` and every ref under `refs/minifactory/`: accepted, the same reads `rules check` and a push make, with no network.

**Review focus.**
- Unsent: a ref never fetched, a ref written after the last fetch, a ref sent by `push_one`, `push_session`, `push_drive`, `push` and `sync`, and a cleaned drive's content, which is never sent and never unsent (milestone 1).
- `agent.toml` missing, refused (a bad key, or inside the working tree), without `[models]`, with a by-difficulty entry, and with a steward entry that is a table: each role judged as `run --dry-run` judges it (milestone 2).
- `rules.toml` missing, refused, present with no rule, present with a `[steward]` and a running steward session: what `rules check` prints, unchanged (milestone 3).
- A bare repository, a repository without `init`, and no authority: the page shows each as missing with its command, and never fails the whole view (milestone 3).
- The warning line on every page, absent when there is no fault, with the faults in the stated order (milestone 4).

## Milestones

1. **The store says which writes are unsent, and pushes record what they sent, tests first.** `Store::unsent(&self, remote: &str) -> Result<Vec<String>, StoreError>` returns, in name order, each readable ref under `refs/minifactory/` whose object differs from what the tracking ref of `remote` (`refs/remotes/<remote>/minifactory/…`) holds, or that has no tracking ref; the content of a cleaned drive is skipped, as the push skips it (DEC-0014). It reads only, takes no lock and runs no git command. After a push git reports successful, `push_one`, `push_session`, `push_drive`, `push` and `sync` set the tracking ref of each ref they sent to the object they sent, and delete the tracking ref of each content ref they deleted on the remote; a failed push changes no tracking ref. `Store::excludes_local_dir(&self) -> Result<bool, StoreError>` says whether `info/exclude` holds the line `exclude_local_dir` writes, without writing. Store tests in `tests/store/sync.rs`, written first, each failing before the code: a clone with no fetch (every ref unsent); after `sync` (none); a write after `sync` (that ref only); after each of the five pushes (none of what it sent); a cleaned drive's content (never listed); the exclusion before and after `exclude_local_dir`. If git's successful push does not tell which refs landed for the pattern push of `sync`, stop and say so.

2. **Whether `run` could launch each role now, tests first.** A function of `run.rs` returns the path of `agent.toml` and, for the author, coder, reviewer, fixer and steward in that order, whether `run` could launch it now, judged as `run --dry-run` judges a launch: the file is found and read by the same code (`config_path`, `refuse_inside_tree`, `read_config`, exist, reuse them), so a file `run` refuses gives every role that refusal's reason. With a file that reads, the coder can always launch (its model is the mission's, DEC-0029); the author, the reviewer and the steward can when `[models]` has their entry; the fixer is judged on the last fix round, the only one that reads `[models]`. A role that cannot names what to add: `add <role> = "<model>" under [models] in <path>`. Unit tests in `run/tests.rs` on temporary configuration files, written first: no file, a refused file, a file inside the working tree, no `[models]`, every entry, a by-difficulty reviewer, each failing before the code. `run`'s and `run --dry-run`'s output stay byte for byte unchanged.

3. **The facts of the Project page, read as the commands read them, tests first.** One read in `view/` gathers, for the store the view shows: **Configuration**: the project drive's id (`Store::project_drive`, exists) or missing with `minifactory init`; `.minifactory/rules.toml` present with its number of rules, missing with `minifactory init`, or refused with `rules::read_set`'s reason; the `/.minifactory/` exclusion present or missing with `minifactory init`; `.minifactory/checks.toml` with the names of its checks, missing with `create it, then git add -f .minifactory/checks.toml`, refused with `checks::parse`'s reason, or present and untracked with `git add -f .minifactory/checks.toml`. **Authority**: its remote, or none with `minifactory init --authority <remote>`, or the reason `sync::authority` refuses it; and the unsent refs of milestone 1 with their number and `→ minifactory sync`. **Agent**: milestone 2's answer. **Rules**: for each rule, what `rules check` says of it now, in words (`nothing now`, `would propose a mission from <ids>`, `would raise an alert from <ids>`, `would ask a question from <ids>`), or `no rules` when the file is missing or refused, from one function of `rules.rs` that `rules check` also prints from; the steward schedule (`every N missions done`), and `due now`, `due after N more done`, or `running <session>`, or `no [steward] schedule`. A bare repository shows the worktree items as `no worktree`. A read that fails gives that item its error line; the other items and the view go on. The agent path is resolved once at start from the environment, as `view.toml`'s is, and passed in, so tests give a temporary one. Tests on temporary repositories, one per item and case above, written first; `tests/cli/rules.rs` passes unchanged.

4. **The Project page on `0` and the warning line, tests first.** `Page::Project`, key `0`, title `Project`, is the last entry of Ledger, after Questions; its sidebar count is the number of faults (no authority, which includes a refused one; one or more unsent refs; each role that cannot launch), in the accent tone, and none when zero. The page draws the four sections of milestone 3 in that order, each item on its own line with its value and, when something is missing or refused, a `→ <command>` line under it; it has no saved views, no selection and no act key; ↑ and ↓ scroll it when it is taller than the window, and Enter does nothing. While there is a fault, row 4 of the sidebar, under the project selector, reads `<Alert glyph> <first fault> +N · Project` on every page and over tickets, the first fault in the order no authority (`no authority`), unsent (`N unsent`), roles (`<role> cannot run`, or `N roles cannot run`), `+N` the number of other faults and absent when none, cut with `…` to the sidebar; with no fault the row is blank. The help overlay and the key line list `0` for Project, and the `minifactory view` row of `docs/getting-started.md` describes the page and the line. TestBackend and scripted-key tests for each case, written first.

## Checklist

- [ ] `Store::unsent` lists every ref of a clone that never fetched, none right after `sync`, only the written ref after one write past `sync`, none of the refs sent after `push_one`, `push_session`, `push_drive` and `push` succeed, and never a cleaned drive's content; a push refused by the remote leaves the tracking refs as they were; shown by store tests in `tests/store/sync.rs` that fail before the change.
- [ ] `Store::excludes_local_dir` is false in a new repository, true after `exclude_local_dir`, and writes nothing; shown by a store test.
- [ ] For each of author, coder, reviewer, fixer and steward, the launch judgement is: every role refused with the file's reason when `agent.toml` is missing, does not parse, or lies inside the working tree; the coder launchable and the four others not when there is no `[models]`, each naming `add <role> = "<model>" under [models] in <path>`; each launchable when its entry exists, a by-difficulty reviewer included; shown by unit tests in `run/tests.rs`.
- [ ] Still unchanged: `run --dry-run`, `rules check`, `init` and `sync` print what they print today; shown by `tests/cli/run.rs`, `tests/cli/rules.rs`, `tests/cli/init.rs` and `tests/cli/sync.rs` passing unmodified.
- [ ] The Project page of a repository after `init` with an authority and no write since `sync` shows the project drive's id, `rules.toml` with its rules, the exclusion present, the authority's name and `0 unsent`; of a git repository without `init` it shows the drive, `rules.toml` and the exclusion missing, each with `→ minifactory init`, and the authority missing with `→ minifactory init --authority <remote>`; shown by TestBackend tests.
- [ ] With `checks.toml` missing the page says `→ create it, then git add -f .minifactory/checks.toml`; with it present and untracked, `→ git add -f .minifactory/checks.toml`; with two checks, both names; with a file that `checks::parse` refuses, its reason; shown by tests.
- [ ] With a rule that `rules check` reports as proposing from two debts, the page's Rules line names the rule and both ids after `would propose a mission from`; with `[steward] every = 3` and one mission done since the last steward, it shows `every 3 missions done` and `due after 2 more done`; with a running steward session, `running SES-…`; without `rules.toml`, `no rules`; shown by tests on temporary repositories.
- [ ] With an authority and one write after `sync`, the sidebar shows `! 1 unsent · Project` on row 4 (at 200 columns, Unicode) on Home, Inbox, Missions, Settings and over a mission ticket, and the Project entry's count is `1`; with no authority and a missing steward entry it reads `! no authority +1 · Project` and the count is `2`; with no fault row 4 is blank and the entry has no count; shown by TestBackend tests.
- [ ] `0` shows the Project page from Home, Missions and over an open ticket (closing it); `v`, `x`, `a`, `h`, `u` and `d` there change nothing in the store; ↓ scrolls the page at 80 by 20 when it is taller than the window; the key line lists `0 project`; shown by scripted-key tests.
- [ ] A project opened from the selector shows its own Project page, read from that repository; shown by a scripted-key test with a `projects.toml` on a temporary configuration directory.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Context.** DEC-0068's "The Project page" is the authority for the four sections and the warning line. The audit's "No project configured, precisely" section lists what `init` writes and verified each missing piece. `transport.rs` holds the tracking refs (`tracking_root`, `tracking_ref`) and every push; `rules.rs` holds `rules check`; `run.rs` holds the configuration reading of `run`. MIS-0117's mission and report (`work/missions/MIS-0117-the-sidebar-follows-the-model/`, the report once it is written) say how it left `Page`, `Page::key` and the sidebar.

**Choices made by the author**, each a point DEC-0068 leaves open:
- "Writes not yet sent" is a comparison with the tracking refs, kept exact by recording each successful push: the alternative, listing the authority, is a network call every two seconds, and comparing without recording would show every write of `run` as unsent until the next `sync`.
- A refused authority (`sync::authority`'s failure: not a remote name) counts as no authority for the warning line.
- The fixer is judged on the last fix round, the only launch that reads `[models]` (DEC-0029): a missing fixer entry is a fault, since a mission that reaches that round stops.
- The hint names `"<model>"`, not a model: the view does not choose one for the human.
- The Project entry's count is the number of faults, so the page is named at a narrow sidebar where the line is cut.
- The page is a set of lines with no selection: nothing on it opens or acts.

**Existing code to reuse.** `Store::project_drive`, `Store::authority`, `Store::remotes`, `Store::is_tracked`, exist. `sync::authority`, exists. `rules::read_set`, `rules::steward_due_now`, exist; the per-rule outcome is drawn out of `rules::check` into a function both use, the command's output unchanged. `checks::parse` and `checks::FILE`, exist. `run::config_path`, `refuse_inside_tree`, `read_config`, `Models`, exist. The `Alert` icon, added by MIS-0117, exists.

**Tests this mission makes false**, with their new result: the tests MIS-0117 left asserting that `0` shows no page (`ledger_tests.rs`'s `from_key('0')` none, `shell_tests.rs`'s `0` leaving the page): `0` now shows Project. The sidebar-order tests of `ledger_draw_tests.rs` and `shell_tests.rs` gain `Project` after `Questions`. `icons_tests.rs`'s `PAGES`, `theme_tests.rs` and `pacing_tests.rs` gain `0`. Run `git grep -n "from_key\|Page::ALL\|Questions\"" -- crates/minifactory-cli/src/view` after MIS-0117 merges and list in the report each hit that changed.

**Searches run.** `refs/remotes` in `crates`: `transport.rs:80` (the root), `sync.rs:308` (the diverged fix, reads what a fetch wrote: false hit), and tests in `tests/cli/sync.rs` and `boundary.rs` that build tracking refs by hand (false hits: they pass unchanged, since only a successful push now writes them). `fn push` in `transport.rs`: `push_one`, `push_session`, `push_drive`, `push`, `push_locked` (sync's), all in touches. `rules::check` callers: `main.rs` only, unchanged. Mechanical check: every file outside `touches` that these searches hit is named here as a false hit.

**Shared files.** MIS-0118 and MIS-0120 run in the same wave and touch `app.rs`, `draw.rs` and `model.rs`: keep hunks to the `Page` matches, the sidebar's row 4 and a new `view/project.rs` for the read and its drawing. MIS-0120 reads `live.rs`; this mission does not touch it.

**Stop conditions.** If `git push --porcelain` does not let the store tell which refs of `sync`'s pattern push landed, stop and say so. If sharing `rules check`'s outcome changes its output by one byte, stop and say so. If a test needs a file outside `touches`, stop and say so.
