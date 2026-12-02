# MIS-0100 fix brief 1

Mission MIS-0100, reviewed commit `38b6534`, round 1 of 3.

Items in working order: 1.1.

Everything not listed here is a note in the notebook (`review.md`, Notebook candidates), and is not to be touched in this round.

Keep every existing assertion.

### Item 1.1: Draw each mission card's corner fact at 120 and 140 columns

- **Blocks because:** milestone 2 of the mission: "Cards with the glyph before the title, and the corner fact." DEC-0060: "The card's top-right corner holds one short fact: the duration of a live session; a mission's round; `queued 1st` for a queued mission." The review focus names 140 columns, and milestone 2 names 120×40 among its sizes. Below about 160 columns, `draw_card` (`view/draw.rs:794`) leaves the corner out whenever the fact and the identifier do not both fit in the card's inner width. On the five-column Missions board that is every fact longer than three characters.
- **Evidence:** at `38b6534`, `minifactory view` in tmux on a seeded store (three queued missions, two live sessions of 1m and more, a mission in problem after round 3, two merged missions). Missions board, top rows of the first cards:
  - 120×40: `│ MIS-0001      │ │ MIS-0004      │ │ MIS-0005      │ │ MIS-0008      │`. No `queued 3rd`, no `8m48s`, no `round 3` anywhere on the board.
  - 140×40: `│ MIS-0001         │ │ MIS-0004   8m48s │ │ MIS-0005   8m37s │ │ MIS-0008         │`. The durations show, but `queued 3rd` still does not.
  - 160×40: `│ MIS-0001  queued 3rd │ │ MIS-0004       8m48s │ …`.
  The list has no queue position either, so at 120 and 140 columns the queue order is nowhere on the Missions page. The prototype at 120 columns shows a fact on every card.
- **Actor:** the human, running `minifactory view` in a terminal of 120 to 159 columns, which is normal use.
- **Expected:** at 120×40 and 140×40, every Missions board card whose `MissionCard::corner` is not empty shows that fact whole on its first inner row. That covers `queued Nth`, a live duration of one minute or more, `round N`, and the head of a finished mission. The identifier and the other rows may give up room for it.
- **Scope:** `crates/minifactory-cli/src/view/draw.rs` and `crates/minifactory-cli/src/view/shell_tests.rs`.
- **Proof of done:** write first a TestBackend test, rendered at 120×40 and again at 140×40, on a store with each of these:
  - a queued ready mission (`queued 1st`);
  - a mission whose live session started at least 60 s before the reading (a duration such as `1m00s`);
  - a mission in round 1 or more with no live session (`round N`);
  - a merged mission (its head).

  For each card the test asserts that the card's first inner row holds the whole fact. It fails at `38b6534` and passes after. The next reviewer runs `cargo test -p minifactory-cli --bin minifactory view::`, `cargo clippy --workspace --all-targets -- -D warnings`, and `minifactory view` at 120×40 and 140×40 in tmux.
- **Non-goals:**
  - 80 columns, where a Missions card is ten cells wide (note 3).
  - Session cards: their corner already shows at 120 and above.
  - Every other difference from the prototype listed in `review.md`.
  - Suggestion, not required: the prototype draws the fact over the end of the identifier.
- **Depends on:** nothing.
