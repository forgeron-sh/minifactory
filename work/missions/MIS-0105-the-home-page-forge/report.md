# MIS-0105 report

Complete: 10 of 10 checklist lines covered; format, lint and tests pass on 6a00a31. Details in `notes/checks.md`. Files outside the touches: none (view.rs, view/**, docs/getting-started.md and this folder). The stop condition (a frame of the forge over 15 ms at 200x50, release) did not arise: the forge costs 3.5 ms a frame at 163x35 in a debug build, measured in a throwaway test, so a release build is well under.

## What was built

- Milestone 1, `view/forge.rs`: `forge(width, height, moment, ascii)` gives `Option<ForgeCell>` per cell (the ramp character, the gradient step, whether it is the faint step): the prototype's `dither` constants (three octaves of value noise on a 64x64 lattice from seed 7 by a small SplitMix64 of our own, warp, flow, corners, haze, 4x4 Bayer, `█▓▒░·` and `#%+:.`). `banner(width, ascii)` gives the GEO5 rows from 110 columns, the BANNER rows under and the spaced letters in ASCII. `banner_steps` gives each cell's gradient step with the band that crosses once every five seconds.
- Milestone 2, `view/draw.rs`: `draw_home` draws the forge over the content frame (`Pal::gradient`, `draw_forge`), then the name, the line, the counts (each with two cleared cells either side, `clear_around`) and the two cards. Three levels when the block does not fit: name, line and counts; the name without its line; the plain words.
- Milestone 3, `view.rs` and `view/app.rs`: `Clock` (with `Wall`) and `event_loop_on`, which `event_loop` calls with the wall clock. `App::frame_interval` is 1/30 s on Home with no ticket and Motion on, 1/12 s elsewhere with Motion on, none without. `Input::paced(frame, wait)` carries it (default: waits the whole `wait`); `Keys` ends the wait after the frame and says `Next::Other`.
- Guide: one sentence in the `view` row of `docs/getting-started.md`.

## Checklist

| Line | Test | Evidence |
| --- | --- | --- |
| Forge same cells for same inputs | forge_tests::the_same_width_height_and_moment_give_the_same_cells (4 sizes, 5 moments, empty sizes, different moments differ) | passes |
| Corners hotter than the bottom middle on 200x50 | forge_tests::the_top_corners_are_hotter_than_the_middle_of_the_bottom_row (each of 5 moments, both corners, and a margin of 1 step on the mean) | passes |
| 5 rows GEO5 at 120, 3 rows BANNER at 100, ASCII words | forge_tests::the_banner_has_three_faces (also 110 and 109, width 104 and 50, the M's pixels) | passes |
| The band at a known moment | forge_tests::the_band_of_heat_is_at_its_place_at_a_known_moment (2.5 s: step 9 in the middle, base steps 6 and 4, period 5 s, spaces without step) | passes |
| No forge character in the two cards, 200x50 | home_tests::the_cards_hold_no_forge_character_and_are_the_same_with_the_forge_off (also 120x40; every card cell equals the same screen with the forge off, which covers the `·` of the cards' own text, and no block character) | passes |
| Forge off: no ramp character outside name, line, counts, cards | home_tests::with_the_forge_off_no_ramp_character_is_outside_... (200x50 and 120x40) | passes; it also passed before the code, since no forge existed: it guards what must stay |
| Motion off, two frames a second apart identical | pacing_tests::with_motion_off_two_frames_a_second_apart_are_identical_and_with_motion_on_they_differ (the loop on a fake clock; and home_tests::with_motion_off_the_screen_is_frozen...) | passes |
| Home 25 to 30 frames in a second, Missions 10 to 12; no Motion draws only after a key or a read | pacing_tests::home_draws_between_25_and_30_frames_in_a_second_and_missions_between_10_and_12 (30 and 12 counted; the other eight pages 10 to 12), home_with_a_ticket_open_draws_at_the_slow_rate, without_motion_the_screen_is_drawn_only_after_a_key_and_a_read (Home and Missions: 4 draws in 6 s with 2 keys) | passes |
| Over six seconds the store is read three times, Home and Missions | pacing_tests::the_store_is_read_every_two_seconds_whatever_the_frame_rate (the `World` counts 4: the first reading and three; also without Motion), a_key_reads_again_on_r_and_a_frame_never_reads | passes |
| fmt, clippy, test, code rules | notes/checks.md | pass; no unwrap, panic, `let _ =`, `#[allow]`, unchecked index; two `#[expect]` with reasons in forge.rs; no dependency |
| This report | this table | |

Also covered: the faces by width and ASCII on Home, centring within a cell and the two clear cells either side of the line and the counts (home_tests), the block shrinking at 120x24 and 120x20.

## Commands on the final commit

See `notes/checks.md`: fmt and clippy pass; `cargo test --workspace --no-fail-fast`: 680 unit, 988 cli (1 ignored), 702 model, 422 store, 3 doc, 0 failed.

## Tests run against the code before the change

No test guards a fix. Each milestone has its tests commit first: milestone 1 (5 tests, all failing on the empty items), milestone 2 (6 of 7 failing; the seventh guards what stays), milestone 3 (6, failing on a stub that ignored the clock).

## Commits that changed tests

- `shell_tests::home_is_centred_as_the_prototypes_home_and_its_needs_card_gives_short_facts`: setup (forge off, so the row above the counts is blank as it asserts) and the row formula, which now counts the name's header of six rows at 140 columns. One assertion per state, none weakened. In the milestone 2 code commit.
- `pacing_tests`: the tests commit's `Paced` implemented only `next`; the code commit adds its `paced`, with the trait method. Test code of this mission, no existing test.

## Decisions where the mission left room

1. Frame pacing through `Input::paced`, a default trait method, and not through a shorter `wait` of `next`: `Next::Timeout` keeps meaning that the wait for the reading ran out. The scripted inputs of the existing tests, among them those of `overview/screen_tests.rs` (outside the touches), return an instant `Timeout` and expect a reading. Cost if wrong: one method.
2. Reads and frames counted as the checklist reads: frames in the first second after the keys; reads after the first one, at 2, 4 and 6 seconds.
3. The levels when the block does not fit: the line and its blank row first, then the name falls to the plain words (as the prototype's compact mode). DEC-0062 only says the line and the blank rows go first. Cost if wrong: one `fits` chain in `draw_home`.
4. The forge covers the content frame (`win`), not the shell's border; the faint step uses the faint colour (the dim attribute without colour); NO_COLOR keeps the glyphs.
5. A key flood draws on every key, above 30 a second; only the idle wait is paced.

## Assumptions that turned out false

The mission's frame says a test "with a fake clock" suffices; the loop also read its time from `Instant` in two places, now the `Clock`.

## Not done

Nothing.

## Notebook candidates

- `overview/screen.rs` has its own loop with the same wait and has no frame pacing: the view opened from `view --all` goes through `event_loop` and gets it, the overview list does not need it (commit 6a00a31).
- `overview/screen_tests.rs` plays `Opened` on the real configuration directory's `view.toml` (the default `World::settings`), as MIS-0104 noted for `Seen`.
