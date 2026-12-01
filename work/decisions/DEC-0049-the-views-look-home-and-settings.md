+++
id = "DEC-0049"
title = "The view's look: a home page with the name over a dithered forge, six themes named from the forge, Nerd Font icons with Unicode and ASCII sets, and a Settings page kept in view.toml"
status = "accepted"
kind = "architecture"
+++

## Context

DEC-0046 makes the view a shell of pages after the prototype in `docs/prototypes/view-shell.py`. It leaves to this decision:
- the home page;
- the colours;
- the icons;
- motion;
- the settings, and where they are kept.

On 2026-11-30 and 2026-12-01 the human chose these in the prototype, page by page:
- the name drawn large in geometric blocks with a band of light sweeping across it ("the shimmer");
- behind it, the "Forge" background of the logo generator, unchanged, as the home page's only animation;
- six themes with one-word names "of our own";
- Nerd Font icons, since the human's terminal font has them;
- smoother motion, "more frames without speeding the animations up".

The human then delegated the decisions and their acceptance to the supervising agent.

## Choice

### Home

The page of key `1`, and the page the view opens on, centred in the content frame from top to bottom:

1. **The name.** `MINIFACTORY` in the prototype's five-row geometric face (`GEO5`, two cells per pixel) when the content is at least 110 columns wide, in its three-row half-block face (`BANNER`) when narrower, and as the plain words `M I N I F A C T O R Y` in ASCII.
   - It is drawn in the theme's gradient, darker on lower rows.
   - A band of heat sweeps across it from left to right, once every five seconds.
2. **The line** `software built by agents, decided by you`, secondary, when there is room.
3. **The counts.** One line: `◆ N need you`, `● N running`, `○ N queued`, `✓ N done`, with DEC-0041's glyphs, in the colours of their states. The first three are those of the sidebar and of `status`; done is the number of missions in `Done`.
4. **"Needs you"**, a card of the width `min(72, content − 8)`: the rows of the Inbox page, selectable, Enter opening their ticket.
5. **"Running now"**, a card of the same width under it: the live sessions, with their spinner, mission, role, title, id and duration.

When the whole block does not fit, the line under the name and the blank rows go first. Two blank cells either side of every text line keep the background off the text.

**The Forge background** fills the content frame behind the home page, and nothing else:
- heat pours from the top, hottest in the two upper corners, and fades over the first two thirds of the height;
- a faint haze of the same flow reaches the rest of the page;
- it is value noise (three octaves, a 64×64 lattice from a fixed seed) whose flow turns slowly. Its frame of reference drifts with time, so it never repeats visibly;
- it is drawn with an ordered 4×4 Bayer dither in the ramp `█▓▒░·` (`#%+:.` in ASCII), in the theme's gradient, the faintest step in the faint colour;
- cards and text cover it.

The prototype's `dither` function is the reference for the field and its constants.

### Colours

- **Fixed for meaning, in every theme**, on a 256-colour terminal:

  | Meaning | Colour |
  | --- | --- |
  | running | yellow 214 |
  | review | violet 141 |
  | done | green 78 |
  | problem, failed | red 203 |
  | held | orange 209 |
  | secondary text | 245 |
  | faint text and rules | 239 |
  | selection | 255 on 237 |
  | pill background | 236 |

- **The theme** gives a ten-step gradient from dark to hot. Its seventh step (index 6) is the accent: the focused frame, the Inbox count, the human's own views, the focused panel's mark.

  | Theme | Words | 256-colour steps | 16-colour steps |
  | --- | --- | --- | --- |
  | Ember (default) | the forge: coals to white heat | 52 88 124 160 166 202 208 214 220 229 | 1 1 1 1 3 3 3 3 3 7 |
  | Arc | the violet of a welding arc | 54 55 56 93 99 105 141 147 189 231 | 5 5 4 4 5 5 5 7 7 7 |
  | Quench | steel plunged in cold water | 17 18 19 25 31 37 44 51 123 195 | 4 4 4 4 6 6 6 6 7 7 |
  | Patina | copper left to the weather | 22 22 28 34 36 42 79 115 158 194 | 2 2 2 2 2 6 6 6 7 7 |
  | Temper | the straw-to-blue colours of tempered steel | 53 89 125 161 197 203 209 215 221 227 | 5 5 1 1 1 3 3 3 3 7 |
  | Iron | cold metal, no colour | 235 237 239 241 243 245 247 250 253 255 | 0 0 7 7 7 7 7 7 7 7 |

- A terminal with fewer than 256 colours uses the 16-colour steps, and the 16 basic colours for meaning.
- `NO_COLOR`, or a terminal without colour, draws no colour at all and no background. The glyphs and the layout stay (DEC-0041).

### Icons

Three sets, chosen in Settings:

| Set | Content |
| --- | --- |
| Nerd Font (default) | Font Awesome and Octicons glyphs as Nerd Fonts patch them: home, inbox, sessions, drives, decisions, notebooks, questions, settings, branch, merge, commit, host, clock; Powerline caps (U+E0B6 and U+E0B4) round the pills |
| Unicode | the prototype's Unicode marks; no caps |
| ASCII | one ASCII character or two per mark (the prototype's `--ascii` map); `+-|` frames |

- The prototype's `G` map gives every glyph of the three sets, except the state glyphs. Those stay DEC-0041's in the Nerd Font and Unicode sets (DEC-0046): where the prototype differs, as `◍` for running, DEC-0041 wins. The ASCII set maps each state glyph to the prototype's ASCII mark.
- A glyph must be one cell wide in the set it belongs to. The prototype dropped `◐` for this reason.
- Running sessions show a spinner, `⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏`, ten frames a second. In ASCII the glyph does not move.

### Motion and frames

- Every motion follows the clock, never the frame count: a faster frame rate makes it smoother, never faster.
- The view draws up to 30 frames a second on the home page, with no ticket open and motion on. It draws up to 12 elsewhere, for the spinners. Without motion it draws only on a key and on a read.
- Reading the store keeps its own two-second rhythm (DEC-0027), whatever the frame rate.
- Each frame is drawn from the last reading; a frame never reads the store.

### Settings, the page of key `0`

| Section | Row | Values |
| --- | --- | --- |
| THEME | each theme | its name, its words and a swatch of its ten steps in its own colours; Enter applies it at once |
| HOME PAGE | Motion | on or off: the forge, the shimmer and the spinners move |
| HOME PAGE | Forge background | on or off |
| DISPLAY | Icons | Nerd Font, Unicode or ASCII |

Enter toggles or cycles the value of a row.

**Where they are kept.** `view.toml`, in the directory of `agent.toml` (DEC-0013), shared by all projects. The board or list choice of each page (`t`) is kept there too.

```toml
theme = "Ember"
motion = true
backdrop = true
icons = "nerd"        # "nerd", "unicode" or "ascii"

[layout]
missions = "board"    # "board" or "list"
sessions = "board"
```

- It is the human's preference, not a record of the work: no ref, no sync.
- It is written as `views.toml` is (DEC-0048): whole, through a temporary file renamed over it, after each change.
- A missing file, or a missing key, gives the default.
- The whole file is refused, as DEC-0048 refuses `views.toml`, when it does not parse, holds an unknown key, or a value outside the lists above. The view then uses every default. The status line names the file and the first key at fault, and a change in Settings or by `t` is refused with the same line.
- The view writes no `view.toml` in the three cases of DEC-0048: `--read-only`, a project opened from `view --all` or from the selector, and a path inside the working tree (DEC-0033's comparison).
  - In the first two cases the file is still read. Settings shows its values, and Enter on a row says the view is read-only.
  - With the path inside the working tree, the file is not read either.
  - In all three, `t` still switches a page for the session, without saving it.

## Consequences

- No new dependency. The noise, the dither and the banner are written in the view. Glyph widths come from what ratatui already uses.

- DEC-0041's Forgeron look stays for every command but `view` (DEC-0046).
- The view needs a font with the Nerd Font glyphs for its default set. A human without one changes Icons in Settings. That the default can show missing glyphs at the first start is accepted: the human who asked for the view uses a Nerd Font, and the key line names Settings.
- The noise, the dither and the banner are pure functions of time and size, tested without a terminal, on fixed inputs.
- One mission builds Settings, themes, icons and `view.toml`. One builds the home page, its background and the frame pacing.
