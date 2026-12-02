+++
id = "MIS-0105"
title = "View: the home page with the name in geometric blocks, its shimmer, the dithered forge behind it, and frames paced on the clock"
status = "ready"
lane = "light"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0062", "DEC-0060", "DEC-0027"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0062-the-views-look-home-and-settings.md",
  "docs/prototypes/view-shell.py",
  "work/missions/MIS-0104-themes-icons-and-settings/report.md",
  "crates/minifactory-cli/src/view.rs",
]
touches = [
  "crates/minifactory-cli/src/view.rs",
  "crates/minifactory-cli/src/view/**",
  "docs/getting-started.md",
]
drives = []
+++

## Objective

Since MIS-0100, Home shows its counts line and its two cards, Needs you and Running now. DEC-0062 completes it:
- the name `MINIFACTORY` in the five-row geometric face, in the theme's gradient, with a band of heat sweeping across it;
- the line `software built by agents, decided by you`;
- behind everything, the dithered Forge.

The view also starts drawing frames on the clock: 30 a second on Home, 12 elsewhere, none without motion. Reading the store stays at every two seconds. After this mission the view opens on the home page as the prototype shows it.

## Scope

**Out of scope.**
- Any other animation: DEC-0062 keeps the forge, the shimmer and the spinners only.
- A background on other pages: DEC-0062 draws it on Home only.

**Accepted risks.**
- Drawing the forge costs CPU at 30 frames a second on a large terminal. Accepted: it stops on every other page and with Motion or Forge background off.

**Review focus.**
- The field's purity: the same time and size give the same cells. Milestone 1.
- Frames never reading the store, and a read every two seconds whatever the frame rate: milestone 3.
- The narrow faces: under 110 columns, and ASCII. Milestone 2.

## Milestones

1. **The forge and the banner, pure, tests first.**
   - A pure function gives the forge's cells (character and gradient step) for a width, a height and a moment:
     - the prototype's `dither` field: value noise of three octaves on a 64×64 lattice from seed 7, warped and flowing as it does;
     - heat pouring from the top, hottest in the two upper corners, with a faint haze below;
     - the 4×4 Bayer thresholds and the ramp `█▓▒░·`, `#%+:.` in ASCII.
   - A pure function gives the banner's lines for a width: `GEO5` from 110 columns, `BANNER` under, the spaced words in ASCII.
   - Another gives each banner cell's gradient step at a moment, with the sweeping band.
   - Unit tests:
     - the same inputs giving the same cells;
     - the top corners hotter than the middle of the bottom row, on average over fixed moments;
     - the band at a known moment;
     - the three faces.
2. **Home drawn.**
   - In order, centred: the banner, the line, the counts (`◆ N need you`, `◍ N running`, `○ N queued`, `● N done`), the Needs you card (width `min(72, content − 8)`), the Running now card.
   - The line and the blank rows go when the block does not fit.
   - The forge fills the content frame behind them, cards and text covering it, with two clear cells either side of each text line.
   - Motion off freezes it at a fixed moment. Forge background off removes it.
   - TestBackend tests at 120×40 and 200×50, and with Motion and Forge background off.
3. **Frames on the clock.**
   - The loop draws up to 30 frames a second on Home with no ticket open and Motion on, and up to 12 elsewhere. Without Motion, it draws only on a key and on a read.
   - Reading the store stays at every two seconds, on `r`, and after an act. A frame draws from the last reading.
   - Tests with the scripted `Input` and a fake clock: frames counted over a simulated second on Home and on Missions, and reads counted over six simulated seconds.
4. **Guide.** One sentence on the home page.

## Checklist

- [ ] The forge function returns the same cells for the same width, height and moment, shown by a unit test.
- [ ] On 200×50 at fixed moments, the mean gradient step of the top-left and top-right 20×5 corners is above that of the bottom row's middle 20 cells, shown by a unit test.
- [ ] At 120 content columns the banner has five rows of the `GEO5` face. At 100 it has three rows of `BANNER`. In ASCII it is `M I N I F A C T O R Y`. Shown by unit tests.
- [ ] On Home at 200×50, no cell of the Needs you and Running now cards holds a forge character, shown by a TestBackend test.
- [ ] With Forge background off, no cell of Home outside the banner, the line, the counts and the cards holds a character of the ramp, shown by a TestBackend test.
- [ ] With Motion off, two frames a second apart are identical, shown by a test with a fake clock.
- [ ] Over one simulated second, Home draws between 25 and 30 frames and Missions between 10 and 12. Without Motion, Home draws only after a key or a read. Shown by tests with a fake clock and scripted input.
- [ ] Over six simulated seconds with no key, the store is read three times, on Home and on Missions alike, shown by a test counting the fake `World`'s reads.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- **Context.**
  - The prototype's `dither`, `noise`, `fbm`, `geo_banner`, `GEO5`, `BANNER` and `view_home` are the reference.
  - Port the constants as they are. Use your own small seeded generator for the lattice, so it needs no new dependency. The pattern need not match the prototype's bit for bit.
  - `view.rs` holds the loop and its timeouts (exists).
- **Author's choices.**
  - The fake clock is an argument of the loop, as `Input` and `World` are, so tests do not sleep.
- **Stop condition.** If drawing the forge at 200×50 takes more than 15 ms a frame in a release build on the coder's machine, stop and report the measurement. Do not lower the frame rate yourself.
