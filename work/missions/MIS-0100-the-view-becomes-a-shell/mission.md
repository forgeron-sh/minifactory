+++
id = "MIS-0100"
title = "View: the shell, the sidebar, and the Home, Inbox, Missions and Sessions pages, acts unchanged"
status = "ready"
lane = "full"
difficulty = "high"
model = "sonnet"
decided = ["DEC-0060", "DEC-0027", "DEC-0028", "DEC-0030", "DEC-0041"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0060-the-view-is-a-shell-of-pages.md",
  "work/decisions/DEC-0028-the-view-acts-through-the-commands.md",
  "docs/prototypes/view-shell.py",
  "crates/minifactory-cli/src/view/model.rs",
  "crates/minifactory-cli/src/view/app.rs",
  "crates/minifactory-cli/src/view/draw.rs",
]
touches = [
  "crates/minifactory-cli/src/view.rs",
  "crates/minifactory-cli/src/view/**",
  "crates/minifactory-cli/src/overview.rs",
  "crates/minifactory-cli/src/overview/**",
  "crates/minifactory-cli/tests/cli/overview.rs",
  "docs/getting-started.md",
]
drives = []
+++

## Objective

`minifactory view` draws one screen of four sections today: NEEDS YOU, RUNNING, QUEUED and DONE (`view/model.rs`, `view/draw.rs`). DEC-0060 makes it a shell of pages after `docs/prototypes/view-shell.py`. This mission builds:
- the shell and its sidebar;
- the first four pages: Home, Inbox, Missions and Sessions;
- the board and list of the last two.

The acts of DEC-0028 keep their keys, confirmation lines and code, so the human loses nothing the view does today. The later missions build the rest:
- the Ledger pages, Initiatives and the project selector: MIS-0101;
- the tickets: MIS-0102;
- saved views: MIS-0103;
- themes, icons and Settings: MIS-0104;
- the home page's name and background: MIS-0105.

## Scope

**Out of scope.**
- The pages Initiatives, Drives, Notebooks, Decisions, Questions and Settings, and the project selector: MIS-0101 and MIS-0104. The sidebar lists only the pages this mission builds, so no entry leads nowhere.
- Tickets: Enter shows today's detail screen (`model::detail`, exists), drawn inside the content frame. MIS-0102 replaces it.
- Tabs of saved views: MIS-0103.
- Themes, icon sets, `view.toml`: MIS-0104. The accent here is fixed at colour 208, the Ember theme's, and the glyphs are the Unicode set of the prototype's `G` map.
- The home page's banner, background and animation: MIS-0105. Home here is its two cards and its counts line.
- `view --all`'s own screen: unchanged (DEC-0030). Only what it opens, a project's view read-only, now shows the shell.

**Accepted risks.**
- The tests of the four-section layout (`layout_tests.rs`, `screen_tests.rs` and parts of `draw_tests.rs`) are replaced by tests of the shell. What they proved about acts, reading and terminal handling is carried over (checklist).

**Review focus.**
- Each act of DEC-0028, from the pages where its item now appears: milestone 3.
- The board columns for every `MissionState` and every session end: milestone 1.
- Terminal sizes at the edges: 80×24, 80×20, 79×20, 140 and 190 columns for the sidebar's width: milestone 2.
- Counts agreeing with `status` and with `view --all` (MIS-0068's placement): milestone 1.

## Milestones

1. **The pages' model, pure, tests first.**
   - From the snapshot the view already reads (`model::read`, exists, reuse), pure functions give:
     - the sidebar's entries with their counts;
     - the Inbox rows, in `status`'s order;
     - the Missions board's five columns and its list;
     - the Sessions board's four columns and its list;
     - Home's counts line and its two cards.
   - Columns follow DEC-0060's two tables exactly.
   - Unit tests:
     - one mission per `MissionState`, each in its column with its own glyph;
     - one session per end: `Exited` 0, `Exited` non-zero, `TimedOut`, `Interrupted`, `Waiting`, `Failed`, plus the states Running, Stale and Lost;
     - the counts equal to those `status` and `view --all` give on the same store.
2. **The shell, drawn.**
   - DEC-0060's layout on ratatui:
     - the sidebar (`Minifactory`, a blank row, the current project's name, the Top and Workshop entries with counts, `N running` and `N queued` at the bottom), at its three widths;
     - the rounded content frame, the title bar with Board and List on the right where the page has both, and the rule touching the frame;
     - the key line under the frame.
   - Lists in the Linear form of DEC-0060: glyph, id, title, pills, age. Cards with the glyph before the title, and the corner fact.
   - Below 80×20, one line asks for a larger terminal.
   - TestBackend tests at 80×24, 120×40, 170×40 and 200×50, for each page, both layouts.
3. **Keys and acts.**
   - `1`, `2`, `4` and `5` select Home, Inbox, Missions and Sessions, with DEC-0060's numbers. The other digits do nothing until their pages exist. Tab moves between the sidebar and the content. The arrows and `j` `k` move. Left and right change column on a board. `t` switches board and list. Enter opens the detail screen, Esc closes it. `?` shows the help. `r`, `q` and Ctrl-C keep their behaviour.
   - Every act of DEC-0028 applies to the selected row or card where its item appears:
     - an open question and a proposed decision on Inbox;
     - a draft, held, queued or problem mission on Inbox and on Missions.
   - Each act keeps its confirmation line and result line. `--read-only` binds none and says so on the key line.
   - Tests with scripted keys (the `Steps` and `Seen` fakes, exist, reuse): one per act, from each page that shows its item, plus `--read-only`.
4. **Guide.** The `view` paragraph of `docs/getting-started.md` describes the pages and keys in a few lines.

## Checklist

- [ ] One mission in each `MissionState` (Draft, Ready, Running, Review, Done, Problem, Held, Abandoned) lands in DEC-0060's column: Running, Problem and Held in In progress; Done and Abandoned in Done. Each keeps its own glyph. Shown by a model unit test.
- [ ] Sessions land as DEC-0060 says, shown by a model unit test:
  - states Running and Stale in Running;
  - end `Waiting` in Waiting;
  - `Exited` 0 in Ended;
  - `Exited` 1, `TimedOut`, `Interrupted`, `Failed` and the state Lost in Failed.
- [ ] The sidebar's Inbox count, and `N running` and `N queued`, equal what `status` and `view --all` count on the same store, shown by a test on a seeded store that compares them.
- [ ] The sidebar is 22 columns wide at 120 columns, 28 at 170 and 32 at 200. Its first rows are `Minifactory`, a blank row and the project's name. Shown by TestBackend tests.
- [ ] At 80×20 the shell draws. At 79×20 and at 80×19 only the one line asking for a larger terminal is drawn. Shown by TestBackend tests.
- [ ] `1`, `2`, `4` and `5` show Home, Inbox, Missions and Sessions. `3`, `6` to `9` and `0` change nothing. Shown by a scripted-key test.
- [ ] On Missions and Sessions, `t` switches between board and list. The title bar shows `Board  List` with the current one highlighted. On Home and Inbox it shows neither. Shown by TestBackend tests.
- [ ] A session card in the Running column does not contain the word "running". Its corner holds its duration. Shown by a TestBackend test.
- [ ] Rows and cards show the prototype's state glyphs: `◍` running, `◉` review, `●` done, `✕` problem, `‖` held, `○` ready, `◌` draft, and `⊘` abandoned (DEC-0060). Shown by a TestBackend test.
- [ ] With DEC-0028's answer line open, the digits `1` to `9` fill the proposed answer and do not change page, shown by a scripted-key test.
- [ ] Each act of DEC-0028 (answer, ready, accept, reject, release, resolve done, resolve abandoned, hold) shows the same confirmation line as before this mission and writes the same record. It works from Inbox, and, for the mission acts, also from Missions in both layouts. Shown by scripted-key tests on a seeded store.
- [ ] With `--read-only`, none of the act keys `a`, `v`, `x`, `u`, `d` and `h` writes anything, on any of the four pages, and the key line says read-only. Shown by a scripted-key test.
- [ ] Inbox lists what `status` lists, draft initiatives, non-blocking questions and alerts included. `v` on a draft initiative writes nothing, since DEC-0028 has no act on it. A non-blocking question is counted once on its own, as since MIS-0080. Shown by a model test and a scripted-key test; the existing tests on these cases in `view/tests.rs` and `act_tests.rs` pass.
- [ ] `view` still refuses without a terminal, restores the terminal on `q`, Ctrl-C, TERM and HUP, and rereads every two seconds and on `r`. Shown by the existing tests of `view.rs` and `signal_tests.rs`, passing, adapted only where they pressed keys of the old layout.
- [ ] A project opened from `view --all` shows the shell read-only, and `q` there returns to the overview as DEC-0030 says, shown by a test of `overview`'s opened project.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- **The prototype.** `docs/prototypes/view-shell.py` is the source of truth for what the view shows: layout, words, glyphs, keys. Run it with `python3 docs/prototypes/view-shell.py --plain`. Its data is invented: read the store as the view does today, never the prototype's lists. The decisions settle what the prototype cannot: what is read, what is written, and where DEC-0028's acts apply.
- **Exists, reuse.**
  - `model::read`, `place` and `count` (the placement of MIS-0068);
  - `act.rs` whole;
  - the `Input` and `World` traits and `event_loop` in `view.rs`;
  - the test fakes in `act_tests.rs`.
- **Author's choices.**
  - The detail screen stays until MIS-0102, so this mission does not grow by six tickets.
  - The sidebar shows only built pages, so no key leads to an empty page.
  - The accent is fixed at 208 until MIS-0104 makes it a theme.
- **Stop condition.** If keeping an act working from the Missions board needs a change to `act.rs` or to a command's function, stop and say so.
