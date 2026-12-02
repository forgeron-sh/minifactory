# Review 2 of MIS-0100

Reviewed head: `3630e26` on `claude/mis-0100-coder`, after fix round 1. Tests at `172fa63`, code at `3630e26`, on the first review's `d0f86ea` (code of `38b6534`). Lane `full`.

**Verdict: valid.**

**Blocking findings:** none.

**Chores:** none.

The standard is fix brief 1 (item 1.1) and the supervisor's additions (a) to (h) that `fix-round-1.md` lists, each judged against `docs/prototypes/view-shell.py`.

## Items

| Item | Verdict | Seen |
| --- | --- | --- |
| 1.1 corner fact at 120 and 140 | fixed | `every_mission_card_shows_its_corner_fact_whole_at_120_and_140_columns` fails at `172fa63` on the old code (line 722) and passes at `3630e26`. In tmux on a seeded store, every Missions card with a fact shows it whole on its first inner row: at 120, `M… queued 1st`, `MIS-00… 3m07s`, `MIS-… round 3`, `MIS-… 179b904`; at 140, `MIS-… queued 1st`, `MIS-0001   3m19s`, `MIS-0007 round 3`, `MIS-0004 179b904`. `queued 1st`, `2nd` and `3rd` are all on the board, so the queue order is back on the page. |
| (a) Home centred | fixed | The block of the counts line and the two cards is centred with the prototype's `y = max(1, (h - block) / 2)`, without the banner, which is MIS-0105's. Seen at 120×40 and 80×24. |
| (b) Needs you short facts | fixed | `MIS-0003`, `MIS-0009`, `held: reviewer stopped`, `draft to validate`, `needs a decision`, `proposed`, flush right, columns 2, 4 and 14 as the prototype. The view keeps the fact whole up to 24 cells where the prototype cuts at 16 and so cuts its own `draft to valida…`. That is a deliberate, stated improvement, not a difference. |
| (c) title bar | fixed | `Missions` at the column of the rows, `Board  List  t` ending two cells from the frame: identical to the prototype at 120 and 140. |
| (d) blank row under the rule | fixed | Rows and column heads start on the fourth row of the content on every page, as in the prototype. |
| (e) pills | fixed | Captured with escapes at 140: `48;5;236` behind each pill, the dot in its tone (`208`, `209`, `141`), the word in `245`, one cell between pills. Byte for byte the prototype's form. |
| (f) waiting session card | fixed | `◆ coder · MIS-0009` / `on QST-0002`, as the prototype. |
| (g) milestone counts | fixed | `0/1`, `0/3`, `1/1` in the foot; none on done cards. The seed has no lane or difficulty, so the bars and lane were not seen on screen; the test covers the join. |
| (h) key line | fixed | `v validate   1 2 4 5 pages   Tab sidebar   ↑↓←→ move   ⏎ open   t list/board   ? help   q quit`: the prototype's order and spacing, the item's key first, `q quit` kept at 80. |
| vacuous `refs` | fixed | `before` is now taken before the confirmation is drawn. |

## Commands at `3630e26`

- `cargo fmt --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean (rerun after a `touch`, so the cli crate was checked).
- `cargo test --workspace`: cli unit 515, cli integration 885 (1 ignored), model 676, store 385, doctests 1 and 2; 0 failed. Matches the fix round's counts.
- `cargo test -p minifactory-cli --bin minifactory view::`: 133 passed. Stdout holds only the 133 test lines (12 kB) and stderr 177 bytes of cargo's own lines. The whole workspace log has one line that is not a test line, the known `warning: cannot write the session log …: File exists` from a test outside the view. No test writes to the runner's real stdout or stderr.
- The cli integration binary as uid 65534 (`setpriv --reuid=65534 --regid=65534 --clear-groups`, from `/tmp`, `HOME=/tmp/nobodyhome`): 885 passed, 1 ignored, 0 failed, empty stderr.
- `172fa63` (tests only, on the old code), `view::`: 127 passed, 6 failed: exactly the six new tests the fix round names.

## Fix diff

Commits since the reviewed head: `172fa63` (tests), `3630e26` (code, fix round report, and four test corrections). Files: `view/draw.rs`, `view/model.rs`, `view/pages.rs`, `view/shell_tests.rs`, inside the mission's `touches`. The brief's scope for 1.1 was `draw.rs` and `shell_tests.rs`; `model.rs` and `pages.rs` serve the supervisor's (f), (g) and (b).

- **Assertions.** None weaker. The corrections in `3630e26` move a skip from 4 to 5 rows, count the sidebar's width instead of a fixed 24, and read an unpainted background as none. One drops `|| top == 1` from an assertion, which makes it stricter.
- **Acts, read-only and counts.** In tmux, `v` on the draft from the Missions list shows `minifactory mission ready MIS-0005  [y] run, any other key cancels`, and `y` gives `mission MIS-0005 ready Draft one`. Then `status` gives queued 4 and waiting 4, and the sidebar shows `4 queued` and Inbox 4. `view --read-only` shows `read-only` on the key line, and `v` there opens no prompt. The act, read-only and count tests all pass.
- **Reading.** `milestone_counts` reads each milestone of every open mission on each reread. That is one store read per milestone, and it returns a failure when a read fails, as the other reads do.
- **Code rules.** No unwrap, panic or `let _ =` on a result outside tests. The match on `MissionState` in `milestone_counts` is exhaustive. `matches!(…, MilestoneState::Done { .. })` counts one variant, and every other variant safely counts as not done. The string match in `inbox` is on words, not on a project enum.

## What I tried to break

- **The corner at the widths the brief names.** At 120 and 140, a queued card, a live card, a round card and both merged cards each show their fact. Held.
- **Widths outside the brief.** At 80×24 the corner now takes the card's first row and the identifier disappears: `3m49s`, `queu…`, `roun…`, `179b…`. 80 columns is a non-goal of the brief (note 3 of review 1), so this is a note (note 2 below).
- **Home at 80×24.** The block fits, and both cards draw. In the `Running now` card the title runs into the session id (`coder · Runn…SES-0001`). The prototype has the same arithmetic (`clip(…, cw - 32)` at 14, the id at `cw - 18`). Note 1.

## Notebook candidates

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0100 review 2, note 1"
file = "crates/minifactory-cli/src/view/draw.rs"
commit = "3630e26"
kind = "design"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

On Home, a `Running now` row whose role and title are long runs into the session id with no space: `coder · Wide terminal layout for the bo…SES-0004` at 120 columns, `coder · Runn…SES-0001` at 80. The text is cut at `cw - 32` from column 14, and the id starts at `cw - 18`, so they touch. The prototype has the same arithmetic, so the view copies it faithfully.

Cheap: cut the text at `cw - 33`, in the view and in the prototype.
```

```markdown
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0100 review 2, note 2"
file = "crates/minifactory-cli/src/view/draw.rs"
commit = "3630e26"
kind = "design"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

Since fix round 1 the corner fact of a board card takes room before the identifier does. At 120 columns a queued card reads `M… queued 1st`, so its id is lost. At 80 columns every card with a fact shows the fact cut (`queu…`, `roun…`, `179b…`) and no id at all. Fix brief 1 allowed the id to give way at 120 and 140, and left 80 out (review 1, note 3). The prototype keeps the id and puts the age in the corner, with `queued 1st` on the third row, but DEC-0060 puts `queued 1st` in the corner.

A later view mission could choose, for narrow cards: drop the corner below a width, shorten `queued 1st` to `#1`, or move the queue position to the third row as the prototype does. A design choice for a human, with note 3 of review 1.
```

The remaining differences of review 1's note 1 still stand and stay a note: `╭ Title` for `╭─ Title`, no `◆` beside a waiting mission's id, no `merged 2h ago` row, durations as `57s` for `0:43`, `·` for `⌂` before the host, a done row's age for its head, and stale sessions in `Running now`. Review 1's notes 3 and 4 are unchanged.

## Notebook upkeep

- Review 1, note 2 (the vacuous `refs` assertion), not yet filed: fixed by `3630e26`, so it need not be filed.
- Review 1, note 1: to be filed without the items fixed in this round. Fixed: Home centring, short facts, title alignment, blank row, pill background, the waiting card, milestone counts and the key line order.
- **NB-0151** (`view/draw.rs`, an opened project's key line says `q quit`): still open. Fix round 1 kept `q quit` as the last hint.
