# Work

The plan, the decisions and the missions of this repository, following the Nanofactory method (`.nanofactory/METHOD.md`). Plain files, read and edited directly: this repository does not run on Minifactory (DEC-0001). The move to Nanofactory is DEC-0114, still `proposed`.

Start with `plan.md` (what is active), then `product.md`, `decisions/` (the accepted ones are the authority), `tickets.md` and `log.md`.

## Local conventions

- Check command, after each edit: `cargo check -p <crate>`; at the end, `cargo fmt` what you touched and `cargo clippy -p <crate> --all-targets -- -D warnings`. CI (`.github/workflows/ci.yml`) is the gate.
- Mission branches are named `claude/mis-NNNN-...`, so CI runs `minifactory check mission`, which refuses a change outside the mission's `touches`: keep `touches` complete even though METHOD §6 calls it indicative.
- Existing missions keep their numbers, folders and front matter (`difficulty`, `model`, `drives`, no `delivery`); new ones use `.nanofactory/templates/mission.md`.
- New findings and surveys go to `research/` as `RES` entries. `spikes/` is kept as history and receives nothing new.

## The archive

`archive/` keeps, unchanged, what the former flow used:

- `archive/notebook/`: the notes `NB-0001` to `NB-0348` and their triages. The notes still `open` became rows of `tickets.md`, with the note's number and `NB-nnnn` as source.
- `archive/FLOW.md` and `archive/prompts/`: how a mission was run before the move to Nanofactory, with its roles and launch prompts.
- The former rows of the flow log are at the top of `log.md`, in their own columns.

The skills of the former flow (`write-mission`, `write-milestone`, `implement-mission`, `review-mission`, `write-fix-brief`, `apply-fixes`) are still in `.claude/skills/`: they move to `archive/skills/`, and the `nf-*` skills come in, once TSK-0348 is done.
