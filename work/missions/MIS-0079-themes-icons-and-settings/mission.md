+++
id = "MIS-0079"
title = "View: six themes, three icon sets and the Settings page, kept in view.toml"
status = "ready"
lane = "light"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0049", "DEC-0046", "DEC-0048", "DEC-0041", "DEC-0013"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0049-the-views-look-home-and-settings.md",
  "docs/prototypes/view-shell.py",
  "work/missions/MIS-0078-saved-views/report.md",
  "crates/minifactory-cli/src/form.rs",
  "crates/minifactory-cli/src/ui.rs",
]
touches = [
  "crates/minifactory-cli/src/view.rs",
  "crates/minifactory-cli/src/view/**",
  "docs/getting-started.md",
]
drives = []
+++

## Objective

After MIS-0078 the view draws with a fixed accent (208) and the Unicode glyphs. DEC-0049 adds:
- six themes: Ember, Arc, Quench, Patina, Temper and Iron, each a ten-step gradient whose seventh step is the accent;
- three icon sets: Nerd Font (the default), Unicode and ASCII;
- the Settings page on key `0`, where both are chosen together with Motion and the Forge background;
- `view.toml`, which keeps those choices and each page's board or list layout.

## Scope

**Out of scope.**
- The home page's banner, shimmer and background: MIS-0080. Settings already shows their two switches, Motion and Forge background, and stores them; MIS-0080 makes them act.
- Commands other than `view`: DEC-0041 keeps their look, and `ui.rs` keeps its tones unchanged.
- A colour picker or custom themes: DEC-0049 has six fixed themes.

**Accepted risks.**
- Nerd Font glyphs show as missing characters in a font without them, at the first start, until Icons is changed. DEC-0049 accepts it.

**Review focus.**
- A terminal with 16 colours, and `NO_COLOR`: milestone 1.
- Each icon set leaving every glyph one cell wide: milestone 2.
- A `view.toml` with an unknown theme or icon value: milestone 3.

## Milestones

1. **Themes, tests first.**
   - The six themes with their words and their 256-colour and 16-colour steps, from DEC-0049's table. The meaning colours, fixed in every theme, come from the same decision.
   - The accent is the theme's step at index 6, wherever the view used 208 since MIS-0075. The ten steps serve the gradient that MIS-0080 needs.
   - Fewer than 256 colours uses the 16-colour steps. `NO_COLOR`, or no colour, draws no colour at all (`form.rs`'s reader, exists, reuse).
   - Unit tests on the colour chosen for the accent for each theme at 256 and 16 colours. A TestBackend test with colour off reads no colour in any cell.
2. **Icon sets.**
   - The three sets, from the prototype's `G` map and its Nerd Font overrides. The state glyphs stay DEC-0041's in the Nerd Font and Unicode sets, and become the prototype's ASCII marks in ASCII:
     - every glyph the view draws is looked up in the current set;
     - the Powerline caps around pills are drawn only with Nerd Font;
     - ASCII frames use `+`, `-` and `|`.
   - The running spinner `⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏` turns ten times a second. In ASCII, and with Motion off, it does not move.
   - A test asserts that every glyph of every set has a display width of 1, with the width function ratatui uses. TestBackend tests draw a page in each set.
3. **Settings and view.toml.**
   - The page on key `0`, at the bottom of the sidebar:
     - THEME: one row per theme, with its words and a swatch of its ten steps drawn in its own colours, whatever theme is current;
     - HOME PAGE: Motion and Forge background;
     - DISPLAY: Icons.
   - Enter applies a theme at once, toggles a switch, or cycles the icon set.
   - `view.toml`, beside `views.toml` and written the same way (MIS-0078's code, exists, reuse), holds `theme`, `motion`, `backdrop`, `icons` and `[layout]`. `t` on a page saves its layout.
   - A missing file or key gives the default. A file that does not parse, or holds an unknown key or value, is refused whole: every default applies, the status line names the file and the first key at fault, and a change is refused rather than overwriting the file.
   - Nothing is written with `--read-only`, in a read-only project, or with the path inside the working tree (DEC-0049, the cases of MIS-0078, whose check exists, reuse). `t` then switches for the session only.
   - Scripted-key tests on a temporary configuration directory.
4. **Guide.** Settings and `view.toml` in the `view` paragraph.

## Checklist

- [ ] For each of the six themes, the accent at 256 colours is the theme's step at index 6 in DEC-0049's table: 208, 141, 44, 79, 209, 247. Shown by a unit test.
- [ ] At 16 colours, Ember's accent is basic colour 3, and a TestBackend test draws the shell with only colours 0 to 15. Shown by tests.
- [ ] With colour off, no cell of the shell, a list or a ticket has a foreground or background colour set, shown by a TestBackend test.
- [ ] Choosing Quench on the Settings page and pressing Enter changes the Inbox count's colour to 44 in the next frame, and `view.toml` holds `theme = "Quench"`. Shown by a scripted-key test.
- [ ] Every glyph of the Nerd Font, Unicode and ASCII sets has width 1, shown by a unit test over the three sets.
- [ ] In ASCII, the shell's frame is drawn with `+`, `-` and `|` only, and no cell holds a character outside ASCII. Shown by a TestBackend test.
- [ ] The Powerline caps appear around pills with Nerd Font and in no other set, shown by a TestBackend test.
- [ ] `t` on Missions, then a restart on the same configuration directory, shows Missions as a list, shown by a test.
- [ ] With `--read-only`, Enter on a theme says the view is read-only and `view.toml` is unchanged, shown by a scripted-key test.
- [ ] A `view.toml` with `theme = "Rust"` starts with Ember, names the file and `theme` on the status line, leaves the file byte for byte unchanged after a theme change, and refuses that change. Shown by a test.
- [ ] Every command other than `view` prints byte for byte as before: their existing tests pass unmodified.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

- **Context.**
  - `form.rs` decides whether colour is on (exists, reuse).
  - `ui.rs` holds the tones the other commands share. Do not change it: the view's colours live in the view.
  - The prototype's `THEMES`, `apply_theme`, `swatch_pair`, `view_settings` and the `G` map are the reference.
- **Author's choices.**
  - The 256 or 16 colour decision is read from the terminal at start, as the prototype does with `COLORS`. The view does not track a change of terminal while running.
- **Stop condition.** If ratatui reports a width other than 1 for a glyph DEC-0049's sets need, stop and say which. Do not swap it for another glyph without saying so in the report.
