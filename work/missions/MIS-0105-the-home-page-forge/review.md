# MIS-0105 review

Reviewed head: 6587de2 on `mis-0105` (base ffe1501).
Verdict: **valid**.
Blocking findings: none.
Chores: none.

## Checks, case applied

The head 6587de2 differs from the recorded commit 6a00a31 only in `notes/checks.md` and `report.md` (`git diff --stat 6a00a31 HEAD`: 2 files). The record is complete (fmt, clippy, workspace tests with counts), so the first case applies: no whole-suite rerun.

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | passes |
| `cargo clippy --workspace --all-targets -- -D warnings` | passes |
| `cargo test -p minifactory-cli --bin minifactory -- forge_tests home_tests pacing_tests shell_tests::home_is` | 19 passed, 0 failed, 9.71 s for all; none near 10 s each |

No CI result was available to me; I did not run old-code runs (the report names no test that guards a fix).

## Checklist

| Line | Covering test (read) |
| --- | --- |
| Forge same cells | forge_tests::the_same_width_height_and_moment_give_the_same_cells |
| Corners hotter | forge_tests::the_top_corners_are_hotter_than_the_middle_of_the_bottom_row (200x50, five moments, both corners) |
| Banner faces | forge_tests::the_banner_has_three_faces; home_tests::the_name_has_the_large_face_from_110_columns..., in_ascii_the_name_is_the_spaced_letters... |
| Cards hold no forge character | home_tests::the_cards_hold_no_forge_character_and_are_the_same_with_the_forge_off (compares each card cell with the forge-off screen, so it can fail) |
| Forge off: no ramp outside name, line, counts, cards | home_tests::with_the_forge_off_no_ramp_character_is_outside_... (passed before the code too, as the coder says; it guards the exclusion, and the forge-on tests above are what show the forge exists) |
| Motion off, frames identical | pacing_tests::with_motion_off_two_frames_a_second_apart_are_identical_and_with_motion_on_they_differ; home_tests::with_motion_off_the_screen_is_frozen... |
| 25-30 and 10-12 frames; no Motion draws only on key or read | pacing_tests::home_draws_between_25_and_30_frames_in_a_second_and_missions_between_10_and_12; without_motion_the_screen_is_drawn_only_after_a_key_and_a_read; home_with_a_ticket_open_draws_at_the_slow_rate |
| Three reads in six seconds | pacing_tests::the_store_is_read_every_two_seconds_whatever_the_frame_rate (counts the first reading plus three; also a_key_reads_again_on_r_and_a_frame_never_reads) |
| fmt, clippy, tests, rules | above and `notes/checks.md`; no unwrap, panic, `let _ =` on a fallible result or `#[allow]` found in the diff; no dependency added |
| Report maps lines | present |

## Process checks

- Tests before code: each milestone has a tests commit (87f6b0f, 7d20f5f, 948a5b7) before its code commit (2afafbd, fef6609, 6a00a31).
- Touches: all changed files are `view.rs`, `view/**`, `docs/getting-started.md` and the mission folder.
- Existing assertions: the one changed test, `shell_tests::home_is_centred_...`, is judged below.

## The coder's points

- **`Input::paced` as a default method.** Sound. `Next::Timeout` keeps one meaning (the wait for the reading ran out, so the loop reads), and a frame is `Next::Other`, which sets no `reread`; I read the loop and a frame cannot reach `world.read`. The `until_read` is recomputed each turn from the clock, so reads stay at two seconds whatever the frame rate. Inputs that do not override it (the scripted ones, and the overview screen's own loop) behave as before. One nit: `let _ = frame;` in the default body is not on a fallible result, so the rule does not apply, but `_frame` as the parameter name would avoid the pattern (note, not a chore).
- **Key floods above 30 a second.** The line "the loop draws up to 30 frames a second on Home" read literally is false under a flood of keys: each key draws. Not blocking: the mission names no flood, drawing on a key is what keeps the view responsive, and the report states it as decision 5. Note for the human.
- **`shell_tests::home_is_centred_...` changed.** Accepted. The setup now turns the forge off (`backdrop: false`) and the row formula counts the six-row header that Home now has at 140 columns. Each assertion is kept, none weakened; the test still checks the counts row, the card positions and the short facts. The changed expectation follows from the mission (the name now sits above the counts).
- **Fallback when the block does not fit.** Three levels: large name with line, large name without line, plain words in one row. DEC-0062 says the line and the blank rows go first and says nothing further; the mission says the same. The chain is a reasonable reading, tested at 120x24 and 120x20, and the cost of changing it is one `fits` chain. Note: the last level shows the ASCII words even in a Unicode terminal; this follows the prototype's compact mode.

## What I tried to break

- Frames reading the store: read the loop; `Next::Other` never sets `reread`, and the test counts reads with a frame rate of 30. Held.
- Purity of the field: the test compares two calls; `forge` takes only width, height, moment and ascii and uses a seeded generator, no global state. Held.
- Small windows: `draw_home` is only reached at or above `MIN_WIDTH` 80 and `MIN_HEIGHT`; the narrow levels are tested. No panic found by reading `clear_around` (saturating, `within` clamps). I did not run a scratch test at 80 columns; this is read only.

## Notebook candidates

```markdown
+++
id = "NB-NEW-1"
status = "open"
source = "MIS-0105 review 1, note 1"
file = "crates/minifactory-cli/src/view.rs"
commit = "6587de2"
kind = "question"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

A held or repeated key draws a frame per key in `event_loop_on`, so Home can draw above 30 frames a second under a key flood, where the mission's line says "up to 30". Produced by a human holding a key through the terminal's repeat.

A later mission could cap draws by skipping a frame drawn less than a thirtieth of a second ago when the key changed nothing; small, and only worth it if the CPU cost is seen.
```

```markdown
+++
id = "NB-NEW-2"
status = "open"
source = "MIS-0105 review 1, note 2"
file = "crates/minifactory-cli/src/overview/screen.rs"
commit = "6587de2"
kind = "design"
actor = "normal use"
evidence = "read only"
disposition = "none"
+++

The overview screen has its own loop with the same wait and no frame pacing (the coder's report, candidate 1). The view opened from it goes through `event_loop` and is paced; the list itself has no motion. Also its tests play `Opened` on the real configuration directory's `view.toml`, as MIS-0104 noted for `Seen`.

Nothing to do unless the list gains motion; then give it `Input::paced`.
```

```markdown
+++
id = "NB-NEW-3"
status = "open"
source = "MIS-0105 review 1, note 3"
file = "crates/minifactory-cli/src/view.rs"
commit = "6587de2"
kind = "trap"
actor = "plausible misuse"
evidence = "read only"
disposition = "none"
+++

The default body of `Input::paced` is `let _ = frame;`. It is not a fallible result, so `CLAUDE.md` is not broken, but the pattern invites copying. Naming the parameter `_frame` removes it. Trivial.
```

## Notebook upkeep

No open note on files this mission touched was named by the mission; I read none and propose no change. The MIS-0104 note on `Seen` and the real configuration directory is related to NB-NEW-2: leave it open.
