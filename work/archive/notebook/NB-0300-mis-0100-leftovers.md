+++
id = "NB-0300"
status = "open"
source = "MIS-0100 reviews 1 and 2"
file = "crates/minifactory-cli/src/view/draw.rs"
commit = "3630e26"
kind = "defect"
actor = "normal use"
evidence = "tmux replays by the reviewer at 80, 120 and 140 columns"
disposition = "later"
+++

Leftovers of the view's shell. On Home, a long title in the Running now card runs into the session id; the prototype has the same arithmetic, and `cw - 33` fixes it. Since the corner fact always shows, a queued card at 120 columns reads `M… queued 1st`, and at 80 columns a card shows its fact cut and no id: the board is hard to read at 80 columns. Three files outside MIS-0100's touches changed, all forced by it: `status.rs` (a line kept for tests), `ui.rs` (a dead helper removed) and the pty test's first word in `tests/cli/view.rs`.
